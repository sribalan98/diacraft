# Control protocol

Started with `--control <port>`, DiaCraft accepts TCP connections on that port at `127.0.0.1`, the loopback, so only from
this machine. A client can then drive the running window: run commands, look at the document and the window, and take a
screenshot. Tests, agents, the CLI and the MCP server all use it. The commands are those of the registry the menus use:
`engine.execute` is `Session::execute`, so a command behaves the same however it was asked for. What each command does is in
[the command reference](commands/README.md); this page says how to call.

The port is a number from 1 to 65535, given once, as `--control 7997` or `--control=7997`. Without the flag, the
`DIACRAFT_CONTROL_PORT` variable names it. A bad value stops the app before a window opens. The examples here use 7997. The
sibling craft apps default to 7979, so a port in use is not unusual: see [A busy port](#a-busy-port).

**The port has no password.** Any program on the machine can connect and run any command. **Unless the app is started with
roots** ([Keeping files to folders](#keeping-files-to-folders)), the commands that name a file read any file the user can
read. `file.save_as` and `file.export` write any path the user can write. `ui.screenshot` writes a PNG to any folder the
user can write to, and replaces a PNG already there. None of them reaches a
[network share or device path](mcp.md#keeping-files-to-the-folders-you-grant). Start the app with `--control` only while
you drive it. Add `--automation-read-root` and `--automation-write-root` when what drives it is not yours. Web pages cannot
use the port: an HTTP request's first line is not JSON, so the connection is closed before its body is read.

## Requests and answers

One JSON object per line, in and out, ended by `\n`. `\r\n` also works, and blank lines are skipped:

```
{"id": 7, "method": "ui.inspect", "params": {}}
{"id":7,"ok":true,"result":{"app":"diacraft","version":"0.3.0","frames":4,...}}
{"id":8,"ok":false,"error":"unknown method `engine.explode`; the methods are: engine.execute, ..."}
```

- `method` is a string and is required. `params` is an object, left out, or `null`; all three mean `{}`.
- `id` is optional: a number, a string or `null`. The answer carries it back, `null` when there was none.
- The answer is `{"id", "ok": true, "result"}` or `{"id", "ok": false, "error"}`, one line each, in the order the requests
  were sent. A client may send a request, wait for its answer, and send the next on the same connection.
- Every method takes a fixed set of keys. A key it does not know is an error, never ignored, so a client that misspells
  `params` hears about it. The engine does the same for a command's own parameters.

### What closes the connection

The server only ever reads requests. Anything else gets **one** error answer (`{"ok": false, "error": "… closing the
connection"}`). The connection then closes, and whatever the client queued behind the bad line is discarded and never runs:

- text that is not JSON: an HTTP request line, a stray `nc`, a byte order mark, text after the object;
- JSON that is not an object (`[1,2]`, `42`, `null`), or an object with no string `method`;
- bytes that are not UTF-8;
- a line longer than 4 MiB;
- a value nested more than 128 levels deep (`bad JSON (recursion limit exceeded …)`). This is `serde_json`'s own limit,
  kept on purpose: a request cannot make the server recurse deeper;
- a line that does not arrive in time (below).

A request object with a key other than `id`, `method` and `params`, or an `id` that is not a number, a string or `null`, is
a wrong request, not junk. It gets an error answer addressed to it, with `id` echoed when it was valid, and the connection
stays open. A client that gets an error answer to junk should reconnect.

## Limits

| What | Limit | When it is hit |
|---|---|---|
| Connections served at once | 16 | The 17th gets `{"ok": false, "error": "too many control connections …"}` and is closed. A place frees as soon as a connection closes. |
| Length of a request line | 4 MiB (4,194,304 bytes, without the newline) | One error answer, then close. |
| Idle between requests | 5 minutes | The connection closes **without** a line: an error line would be read as the answer to the client's next request. |
| A line, from its first byte to its newline | 30 seconds, absolute: a client that sends a byte at a time gains no time | The error `request line not completed in time`, then close. |
| Writing an answer | 60 seconds | The connection closes, so a peer that does not read cannot hold the writer. |
| The window answering a request | 60 seconds | A timeout error, below. |
| Requests the window answers in one frame | 64 | Later ones wait in the queue, and another frame is asked for. |
| A screenshot waiting for a frame | 8 seconds | An error, below. Not more than one at a time. |
| Size of a screenshot | 128 MiB of pixels (a 4K window at 2x) | An error before anything is captured. |

Each request gets fresh line and write budgets. The 60 seconds for the window to answer are separate from them.

### A request the window did not answer

After 60 seconds the answer is `{"ok": false, "error": "timeout: …"}`, and it says which of two things happened:

- `timeout: the window did not start the request in time; it was withdrawn and will not run`. The window was busy, or its
  frames were not being drawn. The request leaves the queue and never runs, so **retrying is safe**.
- `timeout: the window is still running the request; it may yet complete, so check before trying again`. The window had
  taken it. Look at the document (`document.inspect`) before retrying, or the work may be done twice.

If the window closes before it answers, the error says so (`the window closed before it answered`). That is not a timeout.

### A busy port

If something else already listens on the port, such as another craft app, the app neither exits nor panics. It logs
`control port 7997 is already in use: …`, shows a notice in its status bar (`The control channel is off: port 7997 is already
in use. …`), and runs without the channel. Start it again with another port.

**On macOS** a program listening on every address (`0.0.0.0`) does not hold the port against the app. macOS lets the app's
loopback listener share the port, and the loopback's connections then reach DiaCraft. A program on the loopback itself holds
the port there too.

### A hidden window

A window that is minimised, covered, on another desktop or behind a locked screen runs no frames. The control channel still
answers: the window keeps running its logic a few times a second, about 0.25 s per request behind a locked screen. `frames`
in `ui.inspect` stops counting. `ui.screenshot` asks for a frame anyway, but a locked screen presents none, and the answer is
then the error under [`ui.screenshot`](#uiscreenshot-path).

## Opening web and mail addresses

**A web, FTP or mail address is opened by a person's click only**. Three clicks open one: a Ctrl+click on a
shape with nothing selected, a plain click in Presentation Mode, and a click on a licence name of the splash or the About
panel. Opening a drawing, pointing at a shape and a recalculation open none.

- **`window.followLink` answers the address and opens nothing**, through the channel and through [MCP](mcp.md):
  `{"kind":"web","url":"https://example.org/","opened":false,"note":"..."}`, with `page`, `id`, `link`, `new_window` and
  `extra_info` as `hyperlink.follow` answers them.
- **A click or a key a program sends opens nothing.** `ui.click` and the other `ui.*` input answer `null` as always. A link
  is not handed to the system, and a licence name opens no page. The window's notice (`ui.inspect`) says `Only a person's
  click opens an address, so this was not opened: <address>`, and `openedUrl` stays as it was. A link to a page of this
  drawing is still followed by such a click, and shows its page.
- **Save as Web Page's OK, pressed by a program, writes the page and starts no browser**, even with *Open in browser after
  saving* ticked; the notice then ends with `Only a person's click opens the browser.`
- **`--automation-open-links`** lets `window.followLink`, and nothing else, open the address. It is off unless the person
  gives it at the start, it is read once, and it needs `--control`: without it the program does not start, and says so. No
  command, no `ui.*` input and no settings file switches it on, so a program on the channel cannot change it. With it, the
  address is checked as for a click. The answer's `opened` is `true` when it passed and was handed to the system, or `false`
  with the reason in `note`. When no browser can be started, the window's notice says so with the address. A `ui.click`
  still opens nothing with the option.
- **What is opened** is the address as `hyperlink.follow` writes it: `http`, `https`, `ftp`, `ftps` or `mailto`, at most
  8,192 bytes, with no backslash, control character or invisible mark, and for `http` and `https` no user part before the
  host. The desktop app reads it with the `url` crate and hands the system's browser the text that reading wrote. An address
  that does not parse is refused in words. `openedUrl` in the window state is the last address handed over.

## Deleting a file permanently

**A program cannot say yes to a permanent delete.** No command deletes a file: a program reaches the recent list's Delete
file only by the window's input ([file commands](commands/file.md)). Two of its questions delete for good: the second
question of a bin that cannot take the file (element `bin.delete`, **Delete permanently**), and the question about a safety
copy (element `bin.copy.delete`, **Delete copy**). A `ui.click` or `ui.key` that would say yes to either deletes nothing. The
question stays, and the notice ends `a program cannot say yes to deleting a file permanently`, with where a copy is. Once any
such input has reached one of those questions, its yes takes a press of the person's pointer on the button, not a key.

The other buttons (`bin.keep`, `bin.copy.keep`) and the first question (`bin.move`, `bin.cancel`) answer a program as they
answer a person. Where roots are given, a program moves only a file inside a [write root](#keeping-files-to-folders).

## Keeping files to folders

`diacraft --control 7997 --automation-read-root DIR --automation-write-root DIR` keeps the files that the channel's requests
read and write to the folders named.

- Each flag may be given more than once, as `--flag DIR` or `--flag=DIR`, at most 64 of a kind. A kind with no folder grants
  no access of its kind. A folder that is not there stops the app before a window opens, with status 2.
- A flag without `--control` is an error: nothing is ignored. `DIACRAFT_AUTOMATION_READ_ROOT` and
  `DIACRAFT_AUTOMATION_WRITE_ROOT` give the folders of a kind that has no flag, as a list written as `PATH` is (`:` between
  folders, `;` on Windows). A start with no channel leaves them unused.
- **With neither a flag nor a variable nothing else is limited**: a request may name any path but a network share or a device
  path.
- The rules and the words are [the MCP server's](mcp.md#keeping-files-to-the-folders-you-grant). A path's `..` and links are
  followed, and its real path is compared with the roots. What is opened is the real path, and a read looks at the handle it
  opened. A write is judged again just before the file is made, at the real path of its folder and its own name; a link
  standing at the name is refused. A refusal names the rule and the flag, and holds no path.

| Granted by | Kept to it |
|---|---|
| a read root | Every file a request reads. That is `engine.execute` of the commands that read a file, as [the MCP server's table](mcp.md#keeping-files-to-the-folders-you-grant) names them: `file.open`, `file.new` with a template file, `stencil.open`, `insert.picture`, `orgchart.picture_set`, `data.import` and the others. It is also the window's `shapes.openStencil {path}`, `window.insertPicture {path}`, `window.dropFiles {paths}` (each path) and `window.orgChartDo` with a `path`. |
| a write root | Every file a request writes. That is `engine.execute` of the commands that write a file, as that table names them: `file.save` of the drawing's own file, `file.save_as`, `file.export`, `file.print`, `file.check_compatibility`, `report.export` and the others. It is also the window's `print.start {path}`, and `ui.screenshot {path}`. |

- **A request carries its roots to the threads it starts**: a file read on a thread of its own (`file.open`, a template
  file), a PDF printed by `print.start`, and a screenshot written in the frame that presents it. The print begins in the next
  frame, under the roots of the request that asked for it. The screenshot's path is judged again when it is written.
- **The channel's own input is the channel's.** A frame handed input from `ui.key`, `ui.click`, `ui.text` and the rest runs
  under the roots. It is refused a network share or device path as a request is, with roots or without. So is everything that
  input does. Ctrl+S, or the Save button, on a drawing whose file lies outside every write root is refused in words in the
  window's message. A card the input answers (replace a file, a file changed on the disk, leave the macros out, save changes)
  is answered under the roots, and so is any thread it starts.
- **What a program asks for keeps its roots until it is done**, in the frames that come after too, whoever is at the window by
  then. That covers a comparison (`window.compareDrawings`, OK of its dialog, Compare Again), each phase of Quick Import, the
  question Refresh asks about a file, an Open that waits for a save, and Open and Discard of a recovery copy. It covers a data
  file that is read while the window goes on. A second run takes the roots of whoever asks for it, not those of the run before.
  A program's yes to a data file is good inside its roots only ([Refreshing data](commands/data.md#refreshing-data)).
- **A card is answered under the roots it was raised under.** One a request raised and the person answers still runs under
  the request's roots. One the person raised and the channel answers runs under the roots of the frame that answers it.
- **A question is not raised over another that is waiting.** A window action that would raise one is told in the notice that
  a question waits for its answer. A close of the window is held back, whichever card waits, the one about unsaved changes
  too. So a card the person raises later cannot loosen the roots of one a request raised. A frame handed both the channel's
  input and the person's runs under the roots.
- **What a person does in the window is not limited.** That covers the Open, Save As, Export and Print dialogs, where the
  person picks the file. It covers a file named on the command line, the Replace card of a name the person chose, and a
  stencil the person opened. A
  request that has a drawing read opens that stencil again in the drawing. A **stencil a request opened** is opened again
  under that request's roots, so a link put in its place meanwhile is refused; the answer's `stencil_notes` says so.
- `ui.inspect` answers `automation`: `{read: [folders], write: [folders]}`, or `null` when the channel is kept to none.
- `diacraft-cli mcp --connect` and the default mode cannot limit an app from the command line: start the app with the flags.

## Methods

### `engine.execute {command, params?}`

Runs the command `command`, an id such as `file.new` or `page.add` from `engine.commands`, with `params`, an object; the
command's own parameter doc says what it takes. The answer's `result` is whatever the command returns. An error is the
engine's: an unknown command, a command that cannot run at this moment (`no document open`), bad parameters (with the nearest
key it knows), or a failure. A failed command changes nothing. **A command a lock refuses whole fails. One refused in part
answers `ok` with `locked` and `says`**: a Cut of locked shapes answers `ok`, as it still copies.

`engine.execute` and `engine.commands` cover [the window's own commands](commands/window.md) as well as the engine's. A
command never opens a dialog: `file.save_as` takes the path it is given.

```
{"id":1,"method":"engine.execute","params":{"command":"file.new","params":{}}}
{"id":1,"ok":true,"result":{"history":{"redo":0,"undo":0},"pages":[{"background":false,"id":1,"name":"Page-1"}],"title":"Untitled","version":1}}
{"id":2,"method":"engine.execute","params":{"command":"page.add","params":{"name":"Second"}}}
{"id":2,"ok":true,"result":{"id":2,"name":"Second"}}
```

**A query is answered as any command is, and changes nothing.** It is no step of the history. For one,
`{"id":4,"method":"engine.execute","params":{"command":"shape.connection_edges","params":{"id":1}}}` answers `{page, min_gap,
units_per_inch, scale_note, shapes: [...]}`.

#### `file.open`, answered later

**`file.open` is the one command answered later**, and so is `file.new` with a `template` that is the path of a file. The
window reads the file on a thread of its own, so a large file never holds the window, and answers when the reading ends. The
answer is the command's result, or its error. A `file.new` from a template file gives the same thread, progress card and
answer: the drawing's own result, with `template`, `stencils` and `file`. A template given by id is made at once.

- `file.open` takes `path`, and the optional `edit_template` and `as_copy` of the engine's command. Any other value, or a key
  `file.open` does not take, is an error before the file is read. The drawing that is open stays as it was.
- The result holds the document, and `file` with the reader's counts and first warnings. It holds `stencils` when the file
  names the stencils it opens. It holds `stencil_notes`, a list of sentences, when a stencil the window
  had open was not opened again in the drawing just read.
- The answer is an error at once if another file is being opened (`Still opening <name>: wait for it to finish.`). It is also an
  error, in the engine's words, while a master window of the drawing is open: a program is not asked about the master
  windows. A person who opens or starts a drawing from the File tab is asked.
- A file that cannot be opened leaves the open drawing as it was. If the drawing changes while the file is read, DiaCraft
  keeps the changed drawing and answers the open with an error. The client can ask to open the file again.
- **A file opened while a cancelled read is still parsing waits for it.** A read holds the memory a read may use while it
  runs. The drawing it made counts as part of that read until the window has it, or until it is dropped because nobody
  waits for it. The wait is up to 30 seconds.
- **The file is then read as if the cancelled read had never run.** The same large file can be opened, cancelled and opened
  again at once. The file is refused in words as `out_of_memory` only where it does not fit beside what is open, or where
  the wait ends first.
- The window shows a progress card while the file is read. For a file that could not be opened it shows a message in plain
  words, dismissed with a button.

### `engine.commands`

Every command, with where it sits in the menus, its shortcut, its parameter doc, whether it can run at this moment and, if
not, why (`disabled_reason`). The window's commands are listed after the engine's, with the same fields.

```
{"id":3,"method":"engine.commands"}
{"id":3,"ok":true,"result":[{"id":"app.version","label":"Version","menu":[],"params":"none","shortcut":null,"enabled":true}, …]}
```

### `document.inspect`

The command of that name: the open document, `{title, version, pages: [{id, name, background}], history: {undo, redo}}`, or
the error `no document open` when there is none.

**`pages` is in the order the pages are numbered**: the foreground pages first, in the order the file lists them, then the
background pages, in theirs. That is the order of the page tabs, and the one "Page N of M" in the status bar counts. Page N is
the N-th entry, and `background` says which entries are background pages. The order of the file is not this one: a VSDX file
lists its background pages first, and a save keeps the file's order. The engine's commands name a page by its `id`.

### The views of a drawing

`views` in the window's state is `{arrangement, active, list}`.

- `arrangement` is `tabs`: the view in front fills the drawing area, with a row of tabs when there are several.
- `active` is the id of the view in front.
- `list` holds the views in the order they were opened.
- Each view is `{view, title, number, document, page, zoomPercent, shown, rect}`. Its `title` is the name the tab shows (`plan.vsdx:2`, with a star while the drawing has unsaved changes), and
  `number` the number after the colon. Its `document` is `drawing`, `shown` says whether the view is on the screen, and `rect` is its place
  in the program window in points, `[left, top, width, height]`, or null while it is not shown.

**The other keys of the state (`page`, `zoomPercent`, `pageRect`, `selection` and the rest) are the view in front's.** A
message that names no view works in the view in front at the moment it is answered. To work in another, a program sends
`window.showView` first; messages are answered in the order they came. `ui.click` on a view that is not in front is a press
there. The headless command line and the MCP server have no views.

In `ui.elements` the row of tabs is `view-tab.<id>` and `view-tab.<id>.close`. The Switch Windows menu is
`menu.WindowSwitchWindowsMenuWord.<id>` and `menu.WindowCloseWindow`. The status bar's are `status.switch_windows.window`, or
`status.switch_windows.window.<id>` with several views, and `status.close_window`. In `ui.inspect`, `picture.worker` says
whether the view in front holds a render worker.

### `ui.inspect`

The state of the window:

```
{"app":"diacraft","version":"0.3.0","frames":4,"window":[1280.0,720.0],"revision":1,
 "status":"Untitled · 1 page","document":{"title":"Untitled","pages":1},"notice":null,
 "panics":{"engine":0,"ui":0},"screenshotPending":false,"quitRequested":false}
```

| Key | What it holds |
|---|---|
| `ui` | The window's own state, which the window's commands also answer: [the window state](commands/window.md#the-window-state). |
| `frames` | The frames drawn. |
| `window` | The size in points. |
| `revision` | A number that moves whenever the document does. |
| `automation` | `{read, write}`, the folders the channel is kept to ([Keeping files to folders](#keeping-files-to-folders)), or `null` when it is kept to none. |
| `status` | What the status bar says. |
| `notice` | The text of a notice in the status bar, already escaped, or null. It holds the whole words, whatever the status bar shows of them: a notice that does not fit ends in an ellipsis there, with the whole in a tooltip. `status.notice` in `ui.elements` is the room it is drawn in. |
| `opening` | `{file, seconds}` while a file is being read, else null. |
| `openError` | The message about the last file that could not be opened, until it is dismissed. |
| `saveNote` | The save note on the screen: the list of its parts, in the engine's words for the last save's `carried` field and then its `checked` field (what the file read back differs in), or null. It is no warning. A program that saves with `engine.execute` gets `carried` and `checked` in the result, and no card. |
| `importNote` | The import card on the screen, or null. It holds the card's sentences, the engine's words for the `imported` field of the last open of an imported format (listed below the table). The first says the file was opened as a drawing of its own; the others say what was left out, drawn plainly or routed again. An open that is no import, `file.new` and closing the card make it null. `engine.execute` of `file.open` answers `imported`, with no card. |
| `picture` | The pictures of the page the render worker was asked for and gave (`requested`, `received`), and whether one is awaited (`busy`). The key `tookMs` is how long the last took. The key `shown` is the one on the screen: its size, `litPixels` (the pixels that are not clear), and `rough` (drawn within the short limits of a view that moved). |
| `findings` | The list behind the status bar's small mark, `{count, lines}`, in plain words. |
| `panics` | The panics the guards caught, in the engine and in the window. Each is a bug, and the window carried on. |
| `themeTiles` (in `ui`) | `{made, kept}`: the pictures of Effects and Connectors tiles the window has made in this run, and those it keeps. |

**The imported formats** are draw.io diagrams, Excalidraw and scene JSON drawings, legacy XML drawings (`.vdx`, `.vsx`,
`.vtx`), BPMN process models, Mermaid flowcharts, DOT graphs and GraphML graphs.

**A notice goes** eight seconds after the window first shows it, by the window's clock, or when the next command that changes
something succeeds, whichever is first. A query such as `document.inspect` does not take it away. A print's or an export's
notice stays until the work ends.

**A panic in drawing is the window's own.** `panics.ui` counts a frame that the render worker or the renderer's own net lost,
and each shape the renderer lost to a bug, so a page that drew blank never reads as 0. `picture.caughtPanics` splits that
count into `framesLost` and `shapesLost`. `picture.lost` is the sentence the page shows over itself when its drawing failed
and nothing is on it, null otherwise; the element `canvas.lost` is that sentence on the page.

### What an answer describes

The window answers the requests it has at the start of a frame, before it draws that frame, at most 64 in a frame. So what
an answer says of the screen is either **worked out at that moment** or **what the last frame drew**. A client that sends a
command and reads at once must know which:

| What | Describes | So |
|---|---|---|
| the answer of a window command, and `ui.inspect`'s `ui` | the window's state **as it is when the answer is made**. The view (`pageRect`, `pointsPerInch`, `zoomPercent`) is worked out from the zoom and the middle of the view the command left, with the drawing area of the last frame. The tool, the panes, the dialogs and the selection are the window's own state, which a command has already changed | a `view.pan` or `view.zoom` and a `ui.inspect` in the same batch agree; nothing to wait for |
| `ui.elements`, and `picture`, `findings` and `frames` in `ui.inspect` | **what the last frame drew**: the controls with where each was, the picture of the page, what the renderer left out, the frames drawn | after a command or a drop that changes what is drawn (a pane a selection brings, a menu a click opens), read again once `frames` has grown, or after a `ui.screenshot`, which asks for a frame and answers after it |
| the answer of `ui.click`, `ui.drag`, `ui.move`, `ui.wheel`, `ui.key`, `ui.text` and `ui.release` | **nothing at all**: the events are queued, and the window takes them in the next frames, a press and its release in separate frames | read the effect after a frame, as above |

### `ui.screenshot {path}`

Writes the next frame the window presents to `path` as an 8-bit RGBA PNG, and answers `{"path": "<path>", "width": 1472,
"height": 828}`. The size is in pixels: the window's size in points times its scale.

- `path` must be absolute, end in `.png`, have no control characters, and be in a folder that exists. With
  `--automation-write-root` it must be inside a write root, judged by its real path before any frame is captured and again
  when the frame is written.
- Anything already at `path` must be a regular file. A folder, a named pipe or a link is refused before anything is captured.
- The file is written beside `path` and renamed over it, so it is replaced whole or not at all: a full disk leaves the old
  file.
- Take the screenshot after the commands whose effect you want to see: the frame is the one painted after the requests
  before it.

A locked screen, or a window nobody can see, may present no frame. If none comes within 8 seconds, no file is written, a
frame that arrives later is dropped, and the answer is this error:

```
{"ok": false, "error": "no frame was presented in time, so there is no screenshot (the screen may be locked, or the window minimized or covered)"}
```

A second request while one waits is refused (`a screenshot is already being taken`).

### `ui.elements {prefix?}`

The controls the last frame drew, by name:

```
[{"name": "tab.View", "x": 530, "y": 52, "w": 44, "h": 26, "enabled": true}, …]
```

`x`, `y`, `w` and `h` are in points from the window's top left. `enabled` says whether the control can be used: a control
that does nothing is listed and is not enabled. `prefix` keeps the names that start with it. The list is from the last frame,
so a request sent in the same batch as the click that makes a control appear does not see it: wait a frame.

| Name | The control |
|---|---|
| `tab.<label>`, `tab.overflow`, `tab.overflow.<label>` | a ribbon tab; the overflow button and its rows in a narrow row |
| `tab_end.Comments`, `tab_end.Share` | the buttons at the end of the tab row |
| `ribbon.<tab>.<control id>` | a ribbon control, by the id the ribbon map gives |
| `ribbon.<tab>.group.<label>`, `ribbon.<tab>.fold.<group id>` | a ribbon group, and a group folded to one button |
| `menu.<control id>` | an item of an open menu |
| `menu.orgchart.style.<id>` | a tile of the Org Chart tab's Card Styles gallery (`ribbon.Org Chart.OrgChartCardStyles`): `default`, then the ids of `orgchart.styles` |
| `menu.orgchart.family.<id>` | a tile of its Change Style gallery (`ribbon.Org Chart.OrgChartChangeStyle`): the families `org_family::families` lists |
| `menu.effects.<id>`, `menu.connectors.<id>` | a tile of Design, Variants, Effects and Connectors: the ids of `theme.list`'s `schemes` |
| `qat.Save`, `qat.Undo`, `qat.Redo`, `titlebar.search` | the quick access buttons and the title bar's search |
| `page-tab.<page id>`, `page-tabs.all`, `page-tabs.add` | the page tabs, in their order (foreground, then background), and their two buttons |
| `status.<name>` | the status bar; `status.findings` is the small mark for what could not be drawn |
| `canvas` | the drawing area |
| `canvas.ruler.top`, `canvas.ruler.left`, `canvas.ruler.corner` | the rulers and the corner where they meet, while they show: a drag out of a ruler makes a guide, out of the corner a guide point |
| `canvas.corner_drag.vertical`, `canvas.corner_drag.horizontal` | the two crossed lines while a guide point is dragged out of the corner |
| `canvas.magnifier` | the rectangle a drag of the magnifier (Ctrl and Shift with the left button) is making, while it is dragged |
| `canvas.resizePage` | the paper dimensions during a Ctrl-drag from a page edge or corner with the Pointer Tool |
| `canvas.guide.<id>` | a band along a guide's line, while guides show; its middle is the middle of the area, so a drag that starts there takes a shape under it first |
| `canvas.guide_point.<id>` | the cross of a guide point; a click on it selects nothing, and a drag of the selected one moves it |
| `backstage.<name>` | the File tab's pages |
| `open-error.dismiss` | the button of the message about a file that could not be opened |
| `save-note`, `save-note.dismiss` | the card of the save note and its button |
| `import-note`, `import-note.dismiss` | the card of an import and its close button |
| `macros.save_without`, `macros.save_as_enabled`, `macros.cancel` | the buttons of the card "Leave the macros out?" |
| `opening.cancel` | the Cancel button of the card shown while a file is read |
| `connector.leg.<n>` | while one right-angle connector is selected with the Pointer Tool: the press area of the handle on its leg `n`, counted from the begin |
| `shape.control.<n>` | while one shape with control handles is selected with the Pointer Tool: the press area of the yellow handle of its `Control` row `n`, the row's place from 0 as `shape.controls` lists it (a hidden row has none) |
| `autoconnect.arrow.right`, `.left`, `.up`, `.down` | while AutoConnect's arrows show: their press areas (a drag from one onto a shape joins the two) |
| `autoconnect.flyout`, `autoconnect.flyout.<n>` | while AutoConnect's flyout is open: its card, and its tiles in the order of the masters |

The window state tells what the handles are:

- `legs`: `{connector, handles: [{leg, level, at}], reroute, dragging: {leg, to, raw, snap}}`, or `null` with none.
- `controls`: `{shape, handles: [{index, row, at, drag, tip}], dragging: {index, to}}`, or `null` with none. `at` and `to` are
  in inches on the page, and `drag` is the axes the handle moves along. A control handle can belong to a top-level shape, a
  group, or a member chosen by a second click.
- `points` holds the marks the Pencil shows, with the Pencil on and one shape selected, or `null` with none. It is `{shape,
  vertex, ecc, handles: {centre, major, minor}, marks: [{section, row, kind, at, editable}]}`. `vertex` and `ecc` are `[section, row]` or null, `kind` is `vertex` or
  `control`, and `at` is in inches on the page. A press on the marks sends `shape.vertex_move`, `shape.vertex_add`,
  `shape.vertex_delete`, `shape.segment_bend` or `shape.arc_eccentricity`. Tab, the arrows and Insert reach the vertex
  selected through the window's input hook.

A drag of a control handle sends `shape.move_control {id, row, dx, dy, page}` on release, one undo step. A program sends the
same command itself, and lists the handles with the query `shape.controls`.

#### The Shapes window's elements

| Name | The control |
|---|---|
| `shapes.pane`, `shapes.title`, `shapes.collapse` | the window, its heading and its collapse button |
| `shapes.search`, `shapes.searchArrow`, `shapes.search.button` | the search box, its arrow, and the magnifier (accessible name Start search, and Stop search while a search is on) |
| `shapes.moreResults.<stencil id>`, `shapes.group.<name>` | More results under a heading of the search results, and a heading of the results |
| `shapes.more`, `shapes.moreMenu.<item>` | the More Shapes row and its menu's items |
| `shapes.category.<name>` | a category's row and a folder's, at every depth |
| `shapes.holdsOpen.<name>` | the dot on such a row while a stencil under it is open |
| `shapes.submenu`, `shapes.submenuOf.<name>` | the open submenu, and the list of the open submenu of that category or folder |
| `shapes.more.<name>`, `shapes.open.<name>`, `shapes.more.open` | a stencil's entry in the More Shapes flyout (while it is open), its check, and the Open Stencil row |
| `shapes.titles`, `shapes.stencil.<name>`, `shapes.titles.scrollbar` | the title list, a stencil's row in it, and its scroll bar |
| `shapes.titleMenu.<item>`, `shapes.orderMenu.<item>`, `shapes.tileMenu.<item>`, `shapes.paneMenu.<item>` | the window's menus |
| `shapes.divider`, `shapes.resize` | the dividers |
| `shapes.strip`, `shapes.expand`, `shapes.stripMore`, `shapes.stripMenu.<name>` | the window minimised to a strip |
| `shapes.filter`, `shapes.filter.clear`, `shapes.gallery` | the text field that filters the stencil on view, its clear button, and the scroll region |
| `shapes.tile.<name>`, `shapes.tileId.<master-key>` | a master's tile (and a search result's): by name where the name is unambiguous; by master key always, with the exact identifier returned, including escaped separators for imported masters |

The window state holds `shapeFilter` and `shapeFilterCount`. The filter acts on the stencil on view only.

- **While a search is on, the results take the place of the title list.** `shapes.titles`, every `shapes.stencil.<name>`,
  `shapes.titles.scrollbar` and `shapes.divider` are not drawn. They are drawn again as they were after Stop search. There is
  never a `shapes.stencil.Search Results`.
- **A `ui.click` on a stencil's row `shapes.more.<name>` does what a person's click does.** It answers `null`, as every `ui.*`
  input does. It opens the stencil and shows it (`stencil.open`, then `window.stencil`), or closes a checked one
  (`stencil.close`). It leaves More Shapes and its open submenus open, so the next frame's `ui.elements` still lists the rows,
  `shapes.open.<name>` and `shapes.holdsOpen.<name>` at the places they had. A second `ui.click` on the same element toggles
  the stencil back. A `ui.key` of `Escape`, or a `ui.click` outside the menu, closes it.
- A program that only wants a stencil open or closed sends `stencil.open {id}`, `stencil.close {id}` or
  `window.stencil {stencil}`, which open no menu.

#### The cards a drop opens

- **The Schedule stencils' drop dialog** opens after a person's drop of a calendar, a Gantt Chart frame or a timeline. Their
  menu rows Configure, Options and Configure Timeline open it too. The window state's `scheduleDialog` is `null` when it is
  closed, else `{id, command, kind, params, error}`: the command OK sends (`calendar.configure`, `gantt.chart` or
  `timeline.configure`), the params its fields hold, and the engine's words for a refused OK. Its elements are
  `schedule.<param>` for each field, `schedule.<param>.item.<n>` for a list's rows, `schedule.working_days.<day>` for a working
  day, `schedule.error`, `schedule.ok` and `schedule.cancel`. A program sends those commands itself: `engine.execute` of
  `shape.drop` builds the shape with its defaults and opens no dialog.
- **The card of Repeat Plants** opens from the row Repeat Plants of a plant's right-click menu,
  `menu.ShapeAction.RepeatPlants`. The window state's `repeatPlants` is `null` when it is closed, else `{id, page, name, rows,
  columns, line, error}`. The keys `rows` and `columns` are the text of the two fields, 1 and 5 as they come up. The key
  `line` is the sentence under them: how many plants and
  how far apart, or what is wrong with the fields. `error` holds the engine's words for a refused OK. OK (`repeat.ok`) is off
  while a field is no whole number from 1 to 50, or the block is past 400 plants. Its elements are `repeat.rows`,
  `repeat.columns`, `repeat.line`, `repeat.error`, `repeat.ok` and `repeat.cancel`. OK sends `garden.repeat`, and a program
  sends that command itself.
- What the rules of the raised bed garden and of the electrical panel say of an edit (a command's `follow_notes`) is the
  window's notice in the status bar: the first four written out, and the rest counted. A command opens nothing for a program.

### `ui.click`, `ui.drag`, `ui.release`, `ui.move`, `ui.wheel`, `ui.key`, `ui.text`

Pointer and keyboard input for this window, given to egui as a person's would be, so it reaches every control. It goes to the
window and to nothing else on the desktop. Positions are screen points from the window's top left, or `element` names a
control from `ui.elements` and means its middle.

| Method | Keys |
|---|---|
| `ui.move` | `x`, `y` or `element` |
| `ui.click` | `x`, `y` or `element`; `button` (`left`, `right` or `secondary`, `middle`), `count` (1 to 16), `ctrl`, `shift`, `alt` |
| `ui.drag` | `x`, `y` or `element` to start; `toX`, `toY`; `steps` (1 to 256, default 8), `button`, `ctrl`, `shift`, `alt`; `hold` (`true`: the button stays down where the drag ends, so a drag in progress can be looked at, until `ui.release`) |
| `ui.release` | `x`, `y` or `element` (optional: the pointer moves there first), `button`, `ctrl`, `shift`, `alt`: the release of a drag held by `hold` |
| `ui.wheel` | `x`, `y` or `element`; `dx`, `dy` (notches, or points with `unit: "point"`); `ctrl`, `shift`, `alt`. Ctrl with the wheel zooms the page about that point to the next preset for each wheel event of a notch or more, so one call is one step, whatever its `dy`. Smaller turns, such as points under 50, add up to a notch |
| `ui.key` | `key` (an egui key name such as `Escape`, `Enter`, `A`, or `left`, `plus`), `ctrl`, `shift`, `alt` |
| `ui.text` | `text`, typed as it is: at most 1,000 characters, so a longer text goes in several requests |

The answer is `null` as soon as the events are queued.

- A press and its release, and a key's press and its release, reach egui in separate frames, with the move before the press,
  so a control has seen the pointer over it first.
- In a drag the moves come in a frame of their own between the press and the release, and the release follows in the next
  frame. So a widget that waits for a drag to begin, such as a tile of the Shapes window, sees the pointer move with the
  button down.
- At most 1,024 events wait at once. A request that would go over is refused whole (`synthetic input queue limit`).
- A request is also refused whole, and nothing of it is queued, for any of these:
  - a key it does not know, or a `button` word other than those above;
  - a count or a number of steps that is 0 or over its limit;
  - a `ui.text` of more than 1,000 characters;
  - a `ctrl`, `shift` or `alt` that is not true or false, or a `unit` other than `point`;
  - `x` without `y` or `y` without `x`, in `ui.release` too;
  - a point or a drag step that is no finite screen point, or a name `ui.elements` did not list.

### `ui.resize {width, height}`

Asks the desktop for an inner window size in points, each from 200 to 8,192; the app's own smallest is 480 by 320. The desktop
may give another size: read `window` in `ui.inspect`.

### `app.quit`

Answers `{"ok": true, "result": null}`, and about 150 ms later closes the window, so the answer leaves the process first. The
app then exits with status 0. It asks no question about unsaved changes: a drawing with changes keeps its recovery copy, which
the next start offers.

## The logger

Log records go to standard error and to `<config>/diacraft/logs/diacraft.log`. `<config>` is `$XDG_CONFIG_HOME` or
`~/.config` on Linux, `~/Library/Application Support` on macOS, and `%APPDATA%` on Windows.

- A file named `portable` next to the program (next to the `.app` on macOS) moves the log, with the settings, to
  `config/logs` beside the program. The Windows portable zip ships that marker.
- Each start moves the log to `diacraft.1.log`, and that one to `diacraft.2.log`, so two earlier runs are kept. A log file
  stops growing at 16 MiB.
- With `DIACRAFT_NO_PREFS` set, or `DIACRAFT_CONFIG_DIR` set and empty, there is no log file. `DIACRAFT_CONFIG_DIR` set to a
  folder moves the log, with the person's settings, to that folder's `logs` (`docs/architecture.md`, "The person's
  settings").
- `RUST_LOG` sets the levels (`debug`, `warn,diacraft_engine=trace`). The default is `info` for DiaCraft's crates and `warn`
  for the rest.

A window start that crashed or hung before its window was ready is logged by the next start (`an earlier start of DiaCraft
did not finish`). That start's `notice` in `ui.inspect` says so once its window is up (`docs/architecture.md`, "The window's
graphics adapter"). A start with `--control` marks and reports like any other.
