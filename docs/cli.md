# The command line

`diacraft-cli` runs DiaCraft's commands without a window, for scripts and for agents. It reaches the same registry of commands as the menus and the [control channel](control-protocol.md), so a command does the same thing wherever it is asked for. What each command takes and answers is in [the command pages](commands/README.md). This page says how to call them.

The reference app has never been taken apart: what the commands do is DiaCraft's own, and is no claim about the reference app.

```
diacraft-cli mcp [--headless | --connect ADDR] [--automation-read-root DIR]... [--automation-write-root DIR]... [--bundled-fonts]
diacraft-cli run [--cmd ID [--params JSON] | --commands FILE|-]... [--bundled-fonts]
diacraft-cli commands
diacraft-cli oracle FILE... [--json] [--source NAME]
diacraft-cli oracle --aggregate REPORTS... [--cap N]
diacraft-cli export FILE --out PATH [--page N] [--dpi N] [--text text|outlines] [--transparent] [--bundled-fonts]
diacraft-cli report FILE --list
diacraft-cli report FILE --report ID --out PATH [--all-pages | --page N] [--separator comma|semicolon|tab]
diacraft-cli convert FILE --out PATH [--drop-macros] [--drop-objects] [--compressed] [--page N] [--dpi N] [--text text|outlines] [--transparent] [--bundled-fonts]
diacraft-cli roundtrip FILE --out PATH [--move DX,DY] [--bundled-fonts]
diacraft-cli roundtrip FILE --out PATH --via diacraft [--edit cell|move|retext|delete|add | --move DX,DY] [--bundled-fonts]
diacraft-cli compare FIRST SECOND
diacraft-cli compare --content FIRST SECOND
diacraft-cli compare --changes OLDER NEWER [--results FILE.csv]
diacraft-cli completions SHELL [--program diacraft|diacraft-cli]
diacraft-cli man [--list | PAGE]
diacraft-cli --color auto|always|never COMMAND ...
diacraft-cli --version
diacraft-cli --help
```

Results go to standard output, and nothing else does. Messages for people, and the log, go to standard error.

| Exit status | Meaning |
|---|---|
| 0 | It did what was asked. A reader that closed standard output early (`diacraft-cli run ... \| head -1`) is no failure. |
| 1 | A step failed, a file could not be read, or a connection could not be made. Standard error says which. |
| 2 | A mistake in the command line: an option that does not exist, a value left out, an option given twice, a word that is not valid Unicode. Nothing ran. |

**A word that is not valid Unicode** (Linux lets a file have such a name) is refused in words, whatever it stands for: it is never read as the nearest text, which would name another file, and nothing is written. Rename the file first. The app, `diacraft`, given such a name as `FILE`, opens its window and says that it cannot open the file.

`--version` and `--help` win over everything else on the line, a mistake included, when they come before a `--`. After a `--` they are file names. With no command at all, the usage goes to standard error and the status is 2.

## Help, colour and the terminal

`diacraft-cli --help` prints one page, and `--help` anywhere on a line prints the same page, after a command too. When standard output is not a terminal, the page is plain text, the same bytes everywhere. At a terminal the same words are wrapped to its width, kept between 40 and 120 columns, and painted. Stripping the colour codes from the painted page gives the plain one.

`--color auto|always|never` is an option of every command, given once, and `auto` is the default. The first rule that matches decides:

| Rule | Result |
|---|---|
| `--color always` | colour, whatever the environment says |
| `--color never` | plain, whatever the environment says |
| (`auto`) `NO_COLOR` set and not empty | plain |
| `CLICOLOR_FORCE` set, not empty and not `0` | colour, even where the output is not a terminal |
| `CLICOLOR=0` | plain |
| the stream is a terminal and `TERM` is neither empty nor `dumb` (a Windows console has no `TERM` and needs none) | colour |
| anything else (a pipe, a file, a dumb terminal) | plain |

Each stream is judged on its own: the help page by standard output, the words of a failure by standard error. Only standard output is wrapped, and only at a terminal, so `diacraft-cli --help | grep ...` finds the same lines everywhere.

```
$ diacraft-cli --help | less -R                  # plain: a pipe
$ diacraft-cli --color always --help | less -R   # painted, for a pager that shows it
$ NO_COLOR=1 diacraft-cli --help                 # plain, at a terminal
$ CLICOLOR_FORCE=1 diacraft-cli --help | less -R # painted, though a pipe
```

**Colour is for people, never for programs.** It is on the help page and on the words that report a mistake or a failed step. The JSON lines, the MCP stream, the exit statuses and the MCP server's notes are the same bytes with every switch on. Every escape code is taken off a plain stream. On Windows a console is put in the mode that reads the codes, and a stream that is no console gets none.

**Options.** An option may stand anywhere, and its value is the next word whatever it begins with: `--out --bundled-fonts` names a file called `--bundled-fonts`. An unknown option, a value left out and an option given twice are mistakes, with status 2. `--` ends the options of every command, so what follows is a file name, `--help` included. Before it, a word with one dash is an unknown option.

## Shell completions

`diacraft-cli completions SHELL [--program diacraft|diacraft-cli]` writes the completion script of a shell on standard output. SHELL is `bash`, `zsh`, `fish`, `powershell` or `elvish`. With `--program diacraft` the script is for the app, `diacraft`, and its own options. Another shell or program is a mistake, with status 2. The script lists the commands of the build that wrote it.

The scripts complete:

- the commands, and the options of each, in every shell;
- the values of an option that takes a few, such as `--text`, `--color`, `--via` and `--dpi`, in every shell but Elvish;
- the command ids of `run --cmd`, in every shell but Elvish, with their labels in zsh, fish and PowerShell;
- files by their type in bash, zsh and fish: a drawing where one is read, a picture where `export` writes one, a `.csv` file where `report` writes one, and folders. A root folder of `mcp` completes as a folder only.

Where each shell looks:

| Shell | For you | For every user |
|---|---|---|
| bash | `diacraft-cli completions bash > ~/.local/share/bash-completion/completions/diacraft-cli` (the bash-completion package loads it), or `source <(diacraft-cli completions bash)` in `~/.bashrc` | `/usr/share/bash-completion/completions/diacraft-cli` |
| zsh | `diacraft-cli completions zsh > ~/.zfunc/_diacraft-cli`, and `fpath=(~/.zfunc $fpath)` before `compinit` in `~/.zshrc` | `/usr/share/zsh/vendor-completions/_diacraft-cli` |
| fish | `diacraft-cli completions fish > ~/.config/fish/completions/diacraft-cli.fish` | `/usr/share/fish/vendor_completions.d/diacraft-cli.fish` |
| PowerShell | `diacraft-cli completions powershell \| Out-String \| Invoke-Expression` in `$PROFILE` (`notepad $PROFILE`) | |
| Elvish | `eval (diacraft-cli completions elvish \| slurp)` in `rc.elv` | |

For the app's options, add `--program diacraft` and name the file `diacraft`, `_diacraft` or `diacraft.fish`.

**The packages.** The `.deb` and the `.rpm` install the scripts of both programs for bash, zsh and fish in the folders of the last column, and the manual pages in `/usr/share/man/man1`. The `.rpm` puts zsh's script in `/usr/share/zsh/site-functions`. A package built for another CPU than the machine's has no scripts, and says so.

The tarball, the Windows zip and the macOS app install none, and their `README.txt` shows the commands above. The AppImage writes them through its command line: `./diacraft-<version>-linux-<cpu>.AppImage --cli completions bash`. The `.msi` adds none, and puts `diacraft-cli` on the `PATH`.

## Manual pages

`diacraft-cli man [--list | PAGE]` writes a manual page on standard output, in the format `man` reads. The pages are `diacraft-cli`, one for each command (`diacraft-cli-run`, `diacraft-cli-export` and so on) and `diacraft` for the app. `--list` names them, one to a line. Read one with `diacraft-cli man diacraft-cli-run | man -l -`. A page says what the help page says.

## Fonts

`run`, `export`, `roundtrip`, a `convert` to a picture or a presentation, and `mcp` in a session of its own read the machine's font folders once, before the first command. The faces found, with the bundled ones, are the faces text is measured and drawn in. `mcp --connect` reads none, because the app's session has its own faces.

`--bundled-fonts` reads nothing from the machine and uses the bundled faces alone, which are the same everywhere. A run and the picture it exports can then be compared between machines. For `convert` the option applies only to a picture or a presentation, and for a drawing type it is a mistake.

A letter the named face lacks is drawn in the first face that has it. A face that holds a glyph only as a picture, such as a colour emoji face, is passed over for that glyph. A letter that no face draws is counted in `skipped` as `MissingGlyphs`, and drawn as the named face's missing-glyph box.

To see why a letter is drawn in a face, run `cargo run --release -p diacraft-text --example explain_fonts -- --family NAME --text TEXT` in a checkout. It prints, for each letter, every face the search looks at and the face chosen.

## `run`

Runs commands in order, in a headless session of its own, and prints one JSON line for each:

```
$ diacraft-cli run --cmd file.new --cmd page.add --params '{"name":"Second"}' --cmd document.inspect
{"command":"file.new","result":{"history":{"redo":0,"undo":0},"pages":[{"background":false,"id":1,"name":"Page-1"}],"title":"Untitled","version":1},"step":0}
{"command":"page.add","result":{"id":2,"name":"Second"},"step":1}
{"command":"document.inspect","result":{"history":{"redo":0,"undo":1},"pages":[{"background":false,"id":1,"name":"Page-1"},{"background":false,"id":2,"name":"Second"}],"title":"Untitled","version":1},"step":2}
```

`step` counts from 0 over everything the run was given, in order, and `result` is the command's own answer. The session starts with no document, so begin with `file.new` or `file.open`. [The command tables](commands/README.md) list what each command takes.

### Where steps come from

| Option | Step |
|---|---|
| `--cmd ID` | The command `ID`, with `{}` as its parameters. |
| `--params JSON` | The parameters of the `--cmd` just before it: a JSON object. Once per `--cmd`, and not before the first. |
| `--commands FILE` | The steps in the file. |
| `--commands -` | The steps on standard input. Once per run. |

Both forms may be mixed and repeated, and the steps run in the order of the options. A `--commands` source is a JSON array of step objects, or one step object per line (JSON Lines). Blank lines are skipped, and a byte order mark at the start is ignored. A step object has `command`, or `id` with the same meaning but not both, and `params`, an object, when the command takes any:

```json
[
  {"command": "file.new"},
  {"command": "page.add", "params": {"name": "Second"}},
  {"id": "document.inspect"}
]
```

An empty source holds no steps, which is no error. Every source is read and every step checked before the first step runs. A step that is not an object, has no command, has a `params` that is not an object or has another key stops the run before anything happens. The error names the source and the step: `--commands steps.json: step 2 (entry 3): …`. A command checks its own parameters when its step runs.

A file of steps that draws two boxes, glues a connector between them and saves the drawing:

```
$ cat steps.jsonl
{"command":"file.new"}
{"command":"shape.drop","params":{"master":"rectangle","page":1,"x":3.0,"y":4.0}}
{"command":"shape.drop","params":{"master":"rectangle","page":1,"x":9.0,"y":6.0}}
{"command":"connector.add","params":{"from":{"id":1,"point":3},"to":{"id":2,"point":1}}}
{"command":"file.save_as","params":{"path":"boxes.diacraft"}}
$ diacraft-cli run --commands steps.jsonl
```

### When a step fails

A step that fails ends the run. Standard error names the failing step, and the status is 1. The lines of the steps before it were printed, and the steps after it do not run. A failed command changes nothing, so the session is as it was.

```
$ diacraft-cli run --cmd file.new --cmd page.rename --params '{"id":99,"name":"x"}' --cmd page.add
{"command":"file.new","result":{"history":{"redo":0,"undo":0},"pages":[{"background":false,"id":1,"name":"Page-1"}],"title":"Untitled","version":1},"step":0}
diacraft-cli: step 1 (page.rename): invalid parameters for `page.rename`: no page has id 99
```

A step that a lock refuses whole fails in the same way, such as a delete or a move of locked shapes alone. A step that the lock refuses in part, and a Cut of locked shapes alone, print their line with `locked` and `says`.

### Files in a run

- `file.open` reads every type the window opens, told by its bytes rather than its name; [File format parity](file-format-parity.md) lists them. A file that cannot be opened is an error that names the kind of trouble, never the path, and the open document stays open.
- A draw.io, Excalidraw, legacy XML or SVG file opens as an untitled drawing with no file. The answer's `imported` says what the open left out or drew plainly.
- A template opens as an untitled drawing made from it, and `edit_template: true` opens the template file itself.
- `file.save` and `file.save_as` write the whole file beside the target and rename it over the target, so a failed save leaves the old file. A link at the path is refused unless it leads to the drawing's own file.
- `file.check_compatibility` says what a `file.save_as` of a path would carry and lose, and writes nothing.
- A save that the target type cannot hold is refused in words, with nothing written.

The [file commands' page](commands/file.md) says what each file command does, under [`.diacraft` files and saves across formats](commands/file.md#diacraft-files-and-saves-across-formats), [`.odg` files](commands/file.md#odg-files), [draw.io files](commands/file.md#drawio-files) and [Legacy XML drawings](commands/file.md#legacy-xml-drawings).

### Limits

The steps are untrusted input. A run takes at most **100,000 steps** and **64 MiB** of `--commands` text, all sources together. A run over either is refused before any step runs.

Parsing JSON takes far more memory than the text is long: about 1.1 to 1.5 GiB for 16 MiB of small objects. A JSON array is parsed whole before its steps can be counted, so two more limits hold:

- The arrays of all `--commands` sources together take at most **16 MiB**. An array over that is refused before it is parsed, and the error says to write one step to a line.
- A line of JSON Lines takes at most **16 MiB**, as a line of the MCP server does.

JSON Lines is parsed a line at a time, so anything bigger goes one step to a line. The parameters of every step are kept until the run ends, so four lines of 16 MiB may hold about 5.6 GiB. Every source is read before the first step runs, so a run that cannot get the memory ends before it has done anything.

## `commands`

Prints every command as a JSON array, in the order the menus list them: its id, label, menu place, shortcut, parameters and whether it can run. A command that cannot run has `enabled: false` and a `disabled_reason`. With no document open, the commands that need one are disabled.

```
$ diacraft-cli commands | head -12
[
  {
    "id": "app.version",
    "label": "Version",
    "menu": [],
    "shortcut": null,
    "params": "none",
    "enabled": true
  },
```

[The command tables](commands/README.md) list the same commands by group. `app.version` answers the version, the build's git description and the year of its commit.

## `mcp`

Runs the [MCP server](mcp.md) on standard input and output, until the client closes its end. A release also holds it as an MCP bundle, `diacraft-mcp-<version>-<system>-<cpu>.mcpb`, which an app that installs MCP servers starts as `diacraft-cli mcp`: [Installing it from a bundle or a directory](mcp.md).

| Option | Backend |
|---|---|
| `--headless` | A session of this process, with no window. |
| `--connect ADDR` | The running app's control channel, such as `127.0.0.1:7997`. Fails with status 1 if nothing answers there, or if what answers is not DiaCraft. |
| neither | Looks for the app at `127.0.0.1:7997` once. If DiaCraft answers, the server uses it; if nothing answers, or another program does, it says why on standard error and runs headless. |

**Automation roots.** `--automation-read-root DIR` and `--automation-write-root DIR` keep the files that the agent's commands read and write to those folders, in a session of this process. Each may be given again for more folders. `DIACRAFT_AUTOMATION_READ_ROOT` and `DIACRAFT_AUTOMATION_WRITE_ROOT` give the folders of a kind that has no flag. [Keeping files to the folders you grant](mcp.md#keeping-files-to-the-folders-you-grant) says more.

- A folder that is not there is status 2, and so is `--connect` with a root flag.
- The default mode with a root flag or variable, and `--connect` with a variable and no flag, stop with status 1 if the app answers. Give `--headless`.
- With a root of either kind, the session keeps every change to your settings in memory only, and says so on standard error when it starts.
- With no root, only a network share or a device path is refused to the agent's commands.
- `run`, `export`, `convert`, `roundtrip`, `oracle` and `compare` have no roots: they read and write the paths typed.

`--bundled-fonts` sets text in the bundled faces alone, in a session of this process ([Fonts](#fonts)). `--connect` with `--bundled-fonts` or with `--headless` is a mistake, with status 2.

The default mode never drives another program. Other Craft apps listen on port 7979 by default and DiaCraft on 7997, so another program on 7997 is possible. DiaCraft asks `ui.inspect` first, goes on only if the answer says `"app": "diacraft"`, and sends nothing else to any other program.

## `oracle`

A harness over a folder of drawings. For each file it reads the bytes as a VSDX package, works every formula cell out with `diacraft-calc`, compares the result with the values and errors the file saved, and prints a report. It opens the file in nothing else.

```
$ diacraft-cli oracle --json --source owner/repo drawing.vsdx
{"bytes":7964,"calc":{"available":true,"cells":{...},"compared":22,"control":{"passed":true,...},"coverage":1.0,"differed":0,"matched":22,...},"category":{...},"formulas":{...},"names":{...},"read":true,"read_report":{...},"saved":{...},"schema":7,"score":{"compared":22,"coverage":1.0,"matched":22,"score":1.0},"sha256":"...","source":"owner/repo"}
```

**A report holds no text of the file.** It holds the SHA-256, the category, the names the spec lists, counts, error classes and values. A text shows only as its length, such as `<text:12>`. A name a person made up, such as a `User` row, is counted and never named.

**Every run begins with a salted control.** A score of 100% proves nothing by itself: a calculator that echoes the saved values gives it. So the harness first scores a small document whose saved values are known to be wrong. The control passes only if every salted cell differs and every honest cell agrees. When it fails, each report has `score: null` and `score_withheld: "control_failed"`, and the status is 1.

**Every scored file is salted too.** After the walk the harness takes a seeded sample of the real cells that agreed, gives each a wrong saved value of its own kind, and works it out again. The sample is the first agreed cell of each kind of value and one in a thousand of the rest, so a second run salts the same cells.

A salted cell that still agrees fails the file, with `score: null` and `score_withheld: "real_salt_failed"`. The status is then 1, after every report. Two allowances let a salted cell agree by design, and `by_allowance` counts them. One is `ATAN2`'s rule for operands of zero length. The other is the pair of cells of an elliptical arc, when the arc is a circle or the salted angle names the other end of the same axis.

| Part of a report | What it says |
|---|---|
| `sha256`, `bytes`, `source` | The file, and where it came from (`--source`). |
| `refusal` | Why the file would not open: a class word such as `not_zip` or `too_many_shapes`, a kind, and a detail in fixed words. A part is named only when its name is package structure. |
| `category` | Drawing, stencil or template; macros or not; the writer; whether the file can be used for formulas and for routing. |
| `read_report` | The sizes the reader's caps are checked against, every warning, and every item the model has no slot for, by class. A refused file has one too. |
| `names`, `saved`, `formulas` | The cells and functions in use, the kinds of saved values, the units, and what did not parse. |
| `calc.control` | What the salted control caught and missed on this run. |
| `calc.cells` | Every cell of the document, counted once: the formula cells and the rest. |
| `calc.compared`, `matched`, `differed` | The formula cells worked out that had a saved value or error to compare. Numbers agree within a relative 1E-9, and `agreed_by_allowance` counts the cells that only an allowance passed. |
| `calc.left_out` | The formula cells left out, by reason, such as `action_cell`, `reads_clock_or_machine` or `themed_operand`. |
| `calc.not_calculated` | The cells that could not be worked out: `unsupported` by function, and `unreached` when the budget ran out. |
| `calc.real_salt` | The real-file salt of this file: the cells salted, caught, passed by an allowance and missed, by kind of value. |
| `calc.differences` | At most 50 differences, each with its sheet, section, row, cell, functions, outcome and the two values. |
| `score` | Cells matched over cells compared, with `coverage`, the cells compared over the formula cells. `null` when nothing was compared or a salt failed. |

Without `--json` the report is a few lines of words. A file that is no package gives a report with its refusal, and status 0. A file that cannot be read from disk is named on standard error, and the status is 1 once the rest are done.

`--aggregate` reads files of `oracle --json` lines and prints one JSON line. Totals come first, then the score pooled over cells, by file, by source, and with each source cut to its first `--cap` files by hash, 5 by default. One hash in two sources is one file. A line that cannot be true stops the aggregate with the file, the line and the reason, and so does a report of an older schema.

## `export`

Writes one page of a drawing as a picture, a vector file or a PDF, or every page as one web page or one presentation, by the extension of `--out`:

```
$ diacraft-cli export drawing.vsdx --page 2 --out page2.svg
{"bytes":18211,"format":"svg","height":816,"out":"page2.svg","page":{"id":3,"name":"Floor plan"},"skipped":[{"count":1,"first":"shape 12: an EMF or WMF picture","kind":"MetafilePlaceholder"}],"width":1056}
```

| Option | What it does |
|---|---|
| `FILE` | The drawing, read as `file.open` reads it. A file that cannot be opened is an error that names the kind of trouble, never the path. |
| `--out PATH` | Where to write, and what: `.png`, `.svg`, `.pdf`, `.html` or `.htm`, or `.pptx`, in any case. The file is written whole or not at all, and is never the drawing itself. |
| `--page N` | The page's number from 1: the foreground pages first, then the background pages, as the page tabs show them. The default is the first foreground page. A web page or a presentation holds every foreground page unless `--page` names one. |
| `--dpi N` | PNG only: pixels to the inch, 96 by default, at most 2400. A page over 16,384 pixels a side or 64 million in all is an error. |
| `--text MODE` | SVG, PDF and web page: `text`, the default, writes letters as text where the face allows it, and `outlines` writes them as paths. |
| `--transparent` | PNG, SVG and PDF: no white paper under the drawing. |
| `--bundled-fonts` | Draw in the bundled faces alone ([Fonts](#fonts)). |

What each format holds:

- **PNG**: the page as the window draws it, in straight RGBA, with the physical size in the file.
- **SVG**: paths in CSS pixels, 96 to the inch, with gradients, clips, blurred shadows and pictures as PNG data. Each shape is a group whose title and description are its alt text. A run of letters is text where each glyph is one letter, and outlines elsewhere.
- **PDF**: one page at the page's size, with vector paths, gradients and pictures. Text is in an embedded subset of the face where its licence allows it, and outlines elsewhere. Shadows, glows, soft edges and reflections are soft masks drawn at 300 dots to the inch.
- **Web page**: one self-contained `.html` file with each page as an inline SVG under its name. A shape's link wraps it, and a closed table holds its shown shape data. The file holds no script and loads nothing. `convert` does not write one.
- **Presentation**: a wide slide for each page, with the page's name as its title and the page as one picture. The shapes, links and shape data cannot be edited in the presentation. A hidden page gives a hidden slide.

`skipped` lists what the page left out or drew by a stand-in, each kind with a count and the first case in words. Examples are an EMF picture whose header cannot be read, a bevel or a 3-D turn, a hand-drawn sketch left plain, and letters written as outlines. The grid, the rulers and the guides are not drawn, as in the window.

The line escapes U+2028 and U+2029, so a program that splits lines at them still reads one line.

**Printing.** `file.print_preview` and `file.print` run in `run` after a `file.open`. `file.print` writes what a printer would get: a PDF with a page for each sheet of paper. [Printing](commands/file.md#printing), on the file commands' page, says how, with the headers and footers.

**Where it writes.** Exactly where `--out` says: the command line has no granted folders. The automation roots belong to `mcp` and to the app's control channel, and the engine's `file.export` keeps to them there.

A mistake in the line, such as no `--out`, an unknown extension, an option for another format or a page below 1, is status 2. A drawing that cannot be opened, a missing page, a page too large and a file that cannot be written are status 1, named on standard error.

## `report`

Runs a shape report on a drawing and writes its rows as a CSV file, or lists the reports:

```
$ diacraft-cli report plan.diacraft --report asset-report --out assets.csv
{"bytes":214,"cut":false,"matched":3,"name":"Asset report","notes":[],"pages":1,"path":"assets.csv","read":5,"report":"asset-report","rows":3,"scope":"page"}
$ diacraft-cli report plan.diacraft --list
{"caps":{"cell_chars":160,"columns":16,"rows":500,"shapes":20000},"reports":[{"columns":[...],"description":"...","id":"inventory","name":"Inventory","provisional":true},...]}
$ diacraft-cli report plan.diacraft --report inventory --all-pages --out inventory.csv
{"bytes":123,"cut":false,"matched":11,"name":"Inventory","notes":[],"pages":2,"path":"inventory.csv","read":11,"report":"inventory","rows":6,"scope":"all"}
```

| Option | What it does |
|---|---|
| `FILE` | The drawing, opened as `file.open` opens it. A template is the file itself. |
| `--list` | Prints each report's `id`, `name`, `description` and `columns`, and the limits. It writes nothing, and goes with no other option. |
| `--report ID` | The report to run, by its id as `--list` gives it or by its name in any letter case. `inventory` counts the shapes of each page by the name of their master. |
| `--out PATH` | The file to write, whose name ends in `.csv` in any letter case. It is written whole or not at all, and is never the drawing. A link at the path is refused unless it leads to the drawing. |
| `--all-pages` | Read every foreground page in order, and put the page's name in a first column, **Page**. Without it one page is read. |
| `--page N` | Read page N, counted as `export` counts the pages; 1 by default. It does not go with `--all-pages`. |
| `--separator WORD` | `comma`, the default, `semicolon` or `tab`, in any letter case. |

The line is the answer of `report.export`: the bytes, the pages read, the shapes matched and read, the rows written, `cut`, `notes` and the `path` as given. A report that matches nothing writes no file: the line has `matched: 0` and a `message`, and the status is 0. The file is UTF-8 with a byte order mark, a heading line, CR LF line ends and RFC 4180 quoting. [Shape reports](commands/file.md#shape-reports), on the file commands' page, says what each report holds.

The status is 0 when the file is written or nothing matched. It is 1 for a drawing that cannot be opened, a missing page or report, or a file that cannot be written, named on standard error without the path. It is 2 for a mistake in the line.

## `convert`

Writes a drawing as another type, by the extension of `--out`. A drawing type is the engine's own Save As, so a refusal is in the engine's words. A picture or a presentation goes the way `export` goes.

```
$ diacraft-cli convert drawing.vsdx --out drawing.diacraft
{"bytes":4446,"carried":{"classes":[],"document_level":false,"macros":false,"objects":false,"signatures_stale":0},"checked":{"as_values":false,"classes":[],"done":true,"reason":null},"copied":0,"format":"diacraft","in":"vsdx","macros_dropped":0,"out":"drawing.diacraft","parts":null,"variant":"diacraft","warning_count":0,"warnings":[]}
$ diacraft-cli convert drawing.diacraft --out drawing.vsdx
{"bytes":6332,"carried":{"classes":[],"document_level":false,"macros":false,"objects":false,"signatures_stale":0},"checked":{"as_values":false,"classes":[],"done":true,"reason":null},"copied":null,"format":"vsdx","in":"diacraft","macros_dropped":0,"out":"drawing.vsdx","parts":{"added":9,"kept":0,"removed":0,"rewritten":0},"variant":"vsdx","warning_count":0,"warnings":[]}
$ diacraft-cli convert flow.drawio --out flow.diacraft
{"bytes":3790,"carried":{"classes":[],"document_level":false,"macros":false,"objects":false,"signatures_stale":0},"checked":null,"copied":0,"format":"diacraft","in":"drawio","macros_dropped":0,"out":"flow.diacraft","parts":null,"variant":"diacraft","warning_count":0,"warnings":[]}
$ diacraft-cli convert drawing.diacraft --out page1.png --page 1
{"bytes":2028,"format":"png","height":425,"in":"diacraft","out":"page1.png","page":{"id":1,"name":"Page-1"},"skipped":[],"width":550}
```

| Option | What it does |
|---|---|
| `FILE` | The drawing, stencil or template, opened as `file.open` opens it, by its bytes. A template is converted as the file itself, not as a drawing made from it. |
| `--out PATH` | Where to write. The extension, in any case, names the type, as the list below says. The file is written whole or not at all, and never over `FILE`, through a link or another spelling of its path. |
| `--page N`, `--dpi N`, `--text MODE`, `--transparent`, `--bundled-fonts` | A picture's options, as `export` has them. A presentation takes `--page` and `--bundled-fonts` alone. For a drawing type each is a mistake in the line. |
| `--drop-macros`, `--drop-objects` | Drawing types only: leave the macro project, or the embedded objects, out of the file written. Without `--drop-macros`, a type that holds no macros refuses a drawing with a project. |
| `--compressed` | A draw.io file only: write its pages compressed. |

The types:

- **Drawings**: `.diacraft`, `.diacraft-stencil`, `.diacraft-template`, the six VSDX types, `.odg`, `.otg`, and draw.io's `.drawio`, `.dio`, `.drawio.svg` and `.drawio.png`. No type writes a `.fodg`.
- **Pictures**: `.png`, `.svg` and `.pdf`, drawn as `export` draws them.
- **Presentation**: `.pptx`, a wide slide for each foreground page, as a picture.

A convert to a drawing type is `file.open` and then `file.save_as`, run as `run` runs them, so it is exactly a Save As. Which pairs the engine writes is the engine's to say:

- A VSDX package goes to any VSDX type, to the `.diacraft` types and to `.odg` and `.otg`.
- A `.diacraft` file goes to the `.diacraft` types, the VSDX types, `.odg` and `.otg`.
- An `.odg` or `.otg` goes to `.odg`, `.otg`, `.diacraft` and the VSDX types. A flat `.fodg` goes to every drawing type, and stays as it was.
- A stencil to `.odg` or `.otg` is refused in the engine's words, with status 1.
- A draw.io file holds every page and no stencil. What it cannot hold is said on standard error, one sentence to a line.

The line is one object, with `in`, `out`, `format` and `bytes` for every type:

| Field | What it says |
|---|---|
| `in` | The type of `FILE`, as `file.open` names it, such as `vsdx`, `diacraft`, `odg` or `drawio`. |
| `out`, `format` | `--out` as it was given, and the type written. |
| `bytes` | The size of the file written. |
| `variant`, `macros_dropped` | A drawing type: the type the save wrote, and how many parts of a macro project it left out. |
| `parts` | A VSDX type: how many parts of the package were kept, rewritten, added and removed. |
| `copied` | A `.diacraft` type: how many entries were copied as they were from the file read. |
| `carried` | A drawing type: what the file carries of the data of the other format, by class. [The format page](diacraft-format.md), section 7.7, says more. It is never a warning. |
| `checked` | A drawing type: what the check after the save found. The file written is read back and compared with the drawing, class by class, and each class that differs is counted. |
| `warning_count`, `warnings` | A drawing type: the count, and the first 20 warnings as `{class, words}`. `class` is a fixed word, and `other` only for a warning no class knows. |
| `page`, `width`, `height`, `skipped` | A picture: the fields of `export`. |
| `slides`, `pages`, `hidden`, `properties_left_out` | A presentation: the fields of `export`. |

**Where it writes.** Exactly where `--out` says, as `export` does. A convert never writes its input, and it makes one file. It converts one file at a time.

A mistake in the line, such as no `FILE`, no `--out`, an unknown extension, an option for another type or a page below 1, is status 2. A file that cannot be opened, a refusal, a missing page and a file that cannot be written are status 1, named on standard error without the path.

## `roundtrip`

A harness for the round trip of many VSDX files:

```
$ diacraft-cli roundtrip drawing.vsdx --out copy.vsdx --move 0.5,-0.25
{"bytes":7964,"changed":{"other":[],"shape_count":1,"shapes":[{"cells":["PinX","PinY"],"other":[],"page":1,"sections":[],"shape":1,"under":[]}]},"model":{"differ":["page 1"],"differ_count":1,"equal":false,"reads_back":true},"moved":{...},"opened":true,"parts":{"changed":["/docProps/core.xml","/…/pages/page1.xml"],"changed_count":2,"identical":15,"in":17,"out":17,...},"saved":true,"sha256":"...","variant":"vsdx",...}
```

It reads a VSDX package, or an OpenDocument drawing ([below](#an-opendocument-drawing-odg-otg)), and opens it as `file.open` does, a template as the file itself. A file of any other format is reported with `opened: false`. With `--move DX,DY` it moves the first top-level shape of the first page that has one by that many inches. It saves to `--out` as `file.save_as` does, and prints one line of JSON about what the save changed. `--out` is never `FILE`, nor a link to it.

| Field | What it says |
|---|---|
| `sha256`, `bytes`, `variant` | The input: its hash, its size and its VSDX type. |
| `opened`, `refusal` | `false` with the refusal's class when the file would not open, with the kind of engine error and of trouble when the engine refused it. |
| `moved` | With `--move`: the page and shape moved, or the kind of engine error. |
| `saved`, `save`, `save_error` | The result of the save, with the class word of each of its first 20 warnings, or the kind of error. |
| `parts` | The two packages part by part: the counts, the identical parts, and the parts changed, added or removed. `expected` names the time of the Save As, which every round trip changes. |
| `model` | Whether `--out` reads back as `FILE` read: `equal`, and what differs. |
| `changed` | The shapes whose cells differ between the two models, by page, shape and cell. With no `--move` it is empty. |

**The line holds no content of the file**: no formula, value, text or name a person made up. It holds the hash, the type, counts, the part names that are package structure, page and shape `ID`s, the spec's cell and section names, and fixed class words. A part with any other name is called `a part`.

A clean round trip of a file DiaCraft wrote changes only `/docProps/core.xml`, which holds the time of the save. A clean round trip of another program's file changes `/docProps/core.xml` and `/docProps/app.xml`, which names the writer. Both add and remove nothing, and have equal content types, relationships and models, and no changed shape. Anything else is a finding.

### An OpenDocument drawing (`.odg`, `.otg`)

```
$ diacraft-cli roundtrip drawing.odg --out copy.odg
{"bytes":10422,"bytes_dropped":{"count":0,"reasons":{}},"element_diff":{"parts":[],"parts_changed":0},"file_identical":true,"format":"odg","headers_rewritten":0,"opened":true,"parts":{"identical":9,...},"parts_identical":true,"read":{...},"rows_reordered":false,"saved":true,"saved_read":{...},"sha256":"...","variant":"odg"}
```

A file named `.odg`, `.otg` or `.fodg`, or whose bytes say it is an OpenDocument drawing, goes another way. The package is read and written again with every entry copied as it is, in the order the entries lie in the file. Then the two packages are compared part by part, and element by element for the XML parts. `--move` is answered with `"moved": {"error": "not_supported"}`. `--out` must have the type's own extension, `.odg` or `.otg`.

| Field | What it says |
|---|---|
| `format`, `variant` | `odg`, and `odg` or `otg`. |
| `opened`, `refusal` | `false` with the class when the package is refused, such as `not_zip`, `not_a_drawing` or `encrypted_package`. The status is 0. |
| `read`, `saved_read` | The package read and the one written: their files, folders and manifest rows, whether they are signed or hold macros, and their warnings by class. |
| `saved`, `save_error`, `out_bytes` | Whether `--out` was written, else why. |
| `file_identical` | The file written is the file read, byte for byte. It is false exactly when one of the next three fields says the copy mended the archive. |
| `bytes_dropped` | The bytes outside every entry that the copy leaves out, by reason, such as `unannounced` or `descriptor_form`. |
| `headers_rewritten` | The entries copied under headers written again from their directory rows, because the local header disagreed. |
| `rows_reordered` | The directory listed the entries in another order than they lie in the file. |
| `parts_identical`, `parts` | Whether every file of one package is in the other with the same bytes, and the parts that differ, by kind. |
| `element_diff` | For each XML part whose tree differs, the elements added, removed, changed and moved, by path. |

A part is named only when the format fixes its name, such as `content.xml`, and is otherwise told by its role. A flat `.fodg` is read and written back through the flat writer with nothing edited, and the line has `form: "flat"`. A clean round trip has `parts_identical` and `file_identical` true and no changed element.

### Through `.diacraft`

```
$ diacraft-cli roundtrip drawing.vsdx --out visit.vsdx --via diacraft --edit retext
{"content":{"class":null,"compared":true,"count":1,"differences":[{"found":"element","part":"/…/pages/page1.xml","path":"/PageContents[0]/Shapes[0]/Shape[0]/Text[0]"}],"expected":[{"found":"text","part":"/docProps/core.xml","path":"/coreProperties[0]/modified[2]/#text[0]","what":"save_time"}],"same":false},"diacraft":{"bytes":6287},"edit":{"kind":"retext","page":1,"shape":1},"format":"vsdx","input":{"bytes":7111,"sha256":"..."},"model":{"differ":[],"differ_count":0,"same":true},"opened":true,"output":{"bytes":7129,"sha256":"..."},"refusal":null,"variant":"vsdx","via":"diacraft"}
```

With `--via diacraft`, a VSDX package or an OpenDocument drawing makes the trip through DiaCraft's own format, in the engine and in two sessions:

1. `file.open` the input, a template as the file itself;
2. with `--edit KIND` or `--move DX,DY`, make the salted edit of the table below;
3. `file.save_as` a `.diacraft` file of the input's kind in a scratch folder of the run, which is removed when the run ends;
4. `file.open` that file in a second session;
5. `file.save_as` the output, `--out`, in the format the input came in, and compare the content of the input and the output.

`--out` must end in a type of the input's format, and is never the input. A `.diacraft` input, a file of a format the engine only imports (draw.io, SVG, a graph and the like), a name of another format and the input as the output are status 1 with words. `--edit` goes only with `--via`, and `--edit` with `--move` is status 2.

Each salted edit acts on the first top-level shape of the first page that has one, with fixed numbers, so the same file gets the same edit on every run:

| `--edit` | Command |
|---|---|
| `cell` | `shape.format {weight: 1.23}` |
| `move` | `shape.move {dx: 0.125, dy: 0.125}` |
| `retext` | `shape.set_text {text: "salt"}` |
| `delete` | `shape.delete`, which takes the glued connectors along |
| `add` | `shape.drop {master: "rectangle"}` at the centre of the page |

| Field | What it says |
|---|---|
| `via`, `format` | `diacraft`, and `vsdx` or `odg`. |
| `input`, `output` | The hash and the size of each file; `output` is `null` until it was made. |
| `opened`, `variant` | Whether the engine opened the input, and its type. |
| `edit` | `null` with no edit, else the kind, page and shape, or an error such as `no_shape`. |
| `diacraft` | The size of the `.diacraft` file, or `null` until it was made. |
| `content` | The content check: `compared`, `same`, `count` and the first 200 `differences`, each a part, a path of element names and a kind. The time of the Save As is in `expected` and is not counted. |
| `model` | Whether the file written reads back as the drawing saved as `.diacraft`, and what differs. |
| `refusal` | `null` when every leg was made. Else the leg refused, such as `open` or `save_back`, the kind of error and the engine's words. |

**A trip that did not finish never says `same`.** A refused leg ends the trip with `refusal` in the line and status 0, and `content.same` and `model.same` are `null`. A scratch folder that cannot be made and a file written that cannot be read back are status 1. The line holds what the plain round trip lets through, and the engine's words of a refusal.

## `compare`

```
$ diacraft-cli compare before.odg after.odg
{"element_diff":{"parts":[{"changed":[{"attribute_count":1,"attributes":["svg:x"],"path":"/office:document-content/office:body/office:drawing/draw:page/draw:rect[2]","reordered":false,"text":false}],"counts":{...},"part":"content.xml",...}],"parts_changed":1},"first":{"opened":true,"read":{...},"sha256":"...",...},"format":"odg","parts":{...},"parts_identical":false,"second":{...}}
```

Compares two OpenDocument drawings part by part and element by element, as `roundtrip` does, so that a harness can plant a difference and see it named. Each file has its `sha256`, `bytes`, `opened` or refusal class, `variant` and `read`. A flat `.fodg` on either side has no parts to compare, and `parts` says `flat_not_compared`. A file that does not open gives its class and status 0; a file that cannot be read from disk is status 1. Nothing is written.

### `compare --content`

```
$ diacraft-cli compare --content before.vsdx after.vsdx
{"content":{"class":null,"compared":true,"count":3,"differences":[{"found":"value","part":"/…/pages/page1.xml","path":"/PageContents[0]/Shapes[0]/Shape[0]/Cell#0/@V"},...],"same":false},"first":{"bytes":7111,"sha256":"..."},"format":"vsdx","second":{"bytes":7110,"sha256":"..."}}
```

The content check of two files of one format: two VSDX packages, or two OpenDocument drawings, a flat one against a package. Spacing, attribute order, prefixes, comments and the way the archive is made are ignored, and a sheet's cells compare as a set. A few forms that say nothing are the same, such as an empty element against none; [the format page](diacraft-format.md), sections 4.4 and 4.5, lists them. The line has `content` as the `--via diacraft` trip has it.

### `compare --changes`

```
$ diacraft-cli compare --changes older.vsdx newer.odg
{"counts":{"data":1,"moved":1,"page_renamed":1,"shape_added":1,"shape_removed":1,"text":1},"cut":false,"items":[{"kind":"page_renamed","page":{"id":1,"name":"Flow"},"words":"Page Flow · Name: was Page-1, now Flow","item":"Name","was":"Page-1","now":"Flow"},...],"notes":[],"other":{"name":"older.vsdx","pages":1,"shapes":3},"same":false,"this":{"name":"newer.odg","pages":1,"shapes":3},"this_is":"newer","total":6}
```

Two drawings of any type `file.open` reads, OLDER first and NEWER second. The line is the answer of the engine's `drawing.compare` with NEWER as the drawing on view: each change with its kind, its words, its page and shape, and the values it was and is. **This line carries the files' own texts, names and values**, because the command is for reading what changed in a person's own files. Neither file is changed.

`--results FILE.csv` also writes the changes to a CSV file: UTF-8 with a byte order mark, the header `Page,Shape ID,Shape name,Shape text,Kind,Item,Was,Now`, and one record for each change. It is written whole or not at all, never through a link.

The status is 0 when both files open, whether or not they differ, and 1 when a file cannot be read or opened. A mistake in the line is status 2: one file or three, `--changes` with `--content`, or a `--results` that is not a `.csv` name or goes without `--changes`. [Compare Drawings](commands/review.md#compare-drawings), on the review commands' page, says more.

## Other input types

`convert` and `export` take these types too, by their extension or their bytes. The line's `in` names the type, and `imported` counts by class what the open approximated or left out, with no text of the file (the names of draw.io's shape libraries, which the app's answer holds, are left out too). `convert` also says each class in a sentence on standard error. A refused file is status 1, with words.

| Type | Input | What it gives |
|---|---|---|
| draw.io | `.drawio`, `.dio`, `.xml`, `.drawio.svg` and `.drawio.png` | An untitled drawing. A library shape opens as a DiaCraft master, or as a rectangle. [Opening a draw.io file](commands/file.md#opening-a-drawio-file) says more. |
| SVG | `.svg` and `.svgz` | An untitled drawing that holds the SVG as one picture. An SVG that DiaCraft keeps but does not draw shows as a placeholder, and `imported` counts it (`svg_picture_placeholder`). |
| Legacy XML | `.vdx`, `.vsx` and `.vtx` | An untitled drawing or stencil. `report` reads them too. `roundtrip` does not take them, because no type writes them. |
| Scene JSON | Excalidraw scenes and their saved clipboard | An untitled drawing of editable shapes, groups, connected labels, freehand and pictures. [The mapping](scene-json-import.md) lists what differs. |
| Graphviz DOT | `.dot` and `.gv` | Editable shapes and glued connectors, laid out when the file gives no layout. |
| GraphML | `.graphml` | Editable shapes, containers and glued connectors, with the graph's data as Shape Data. A compressed `.graphmlz` file is refused. |
| BPMN 2.0 | `.bpmn` | BPMN shapes, pools and glued connectors, with a page for each diagram. |
| Mermaid flowcharts | `.mmd` and `.mermaid` | Editable shapes and glued connectors, laid out in the direction the text asks for. |

No type writes DOT, GraphML, BPMN or Mermaid. **An Excalidraw scene is written** by `convert` and `export` from any drawing but a stencil. `--out x.excalidraw` is one page, the first unless `--page` names another. `--out x.excalidraw.png` or `x.excalidraw.svg` is the picture of that page with the scene inside it, and takes the picture's options. What the file could not keep is said on standard error, one sentence to a line ([Excalidraw scenes](file-format-parity.md#excalidraw-scenes)).

## The settings

`run` and `mcp` in a session of this process open the person's settings, `config.toml`, and the dictionaries and AutoCorrect lists beside it, as the window does. `mcp --connect` uses the window's settings. What a command changes of them is saved as it is made. A drawing is made in the first editing language. The other commands read and write no settings.

- `DIACRAFT_NO_PREFS`, set to anything, even empty: nothing is read or written, and what a run changes is kept in memory until it ends. **A script or an agent that must not touch the person's settings sets it.**
- `DIACRAFT_CONFIG_DIR`: the folder of the settings in place of the platform's, which is `~/.config/diacraft` on Linux, `~/Library/Application Support/diacraft` on macOS and `%APPDATA%\diacraft` on Windows. Set but empty, it does what `DIACRAFT_NO_PREFS` does.
- A problem with the settings, such as a broken file or a folder that cannot be written, is said once on standard error. The command goes on with the defaults or the file's values, and standard output is not touched.

## The log

Log records go to standard error, one line each. `RUST_LOG` sets the level: `off`, `error`, `warn` (the default), `info`, `debug` or `trace`. Any other value is reported, and `warn` is used. Text from a client that a record repeats is escaped first, so a control character in it cannot reach a terminal.

## Times

When `SOURCE_DATE_EPOCH` is a whole number of seconds, the times written into a drawing come from it, so the same commands give the same file. Otherwise the system's clock is read.
