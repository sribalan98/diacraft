# The MCP server

`diacraft-cli mcp` makes DiaCraft's commands available to an agent as [Model Context Protocol](https://modelcontextprotocol.io)
tools, over standard input and output. Every tool ends in the same command registry as the menus and the
[control channel](control-protocol.md), so a command does the same thing however it was asked for. Nothing here claims
what the reference app does.

The server is a single thread with no async runtime. It reads a line, handles it, writes the reply and reads the next, so
replies come in the order of the requests.

## Starting it

```
diacraft-cli mcp --headless               # a session of its own, no window
diacraft-cli mcp --connect 127.0.0.1:7997 # the running app
diacraft-cli mcp                          # the app if DiaCraft answers at 127.0.0.1:7997, else headless
```

A client that starts servers from a configuration lists it as a command:

```json
{"mcpServers": {"diacraft": {"command": "diacraft-cli", "args": ["mcp", "--headless"]}}}
```

| Backend | What it is | The `ui_*` tools |
|---|---|---|
| headless | A session in the server's process. It starts with no document: `command_run` `file.new` makes one. It is gone when the server ends. | Answer `isError`: they need the app. |
| the app | The window started with `diacraft --control 7997`, reached through its control channel. What the agent does is what the person sees, and the person's document is the one it changes. | Work. |

**The server only drives DiaCraft.** Port 7997 is not reserved, and another program may listen there. On every connection
it opens, the server first asks `ui.inspect` and goes on only if the answer says `"app": "diacraft"`. With `--connect` a
different answer is an error (status 1, naming what answered). In the default mode the server runs headless instead and
says so on standard error.

**A reconnect is not invisible.** The app closes a connection that has been idle for five minutes, and the server opens
another before its next call. If nothing answers, or something else does, the call is an error that says `nothing was sent`.
If DiaCraft answers, the server logs a warning on standard error. An app restarted in between holds a different document,
and a page id from earlier can name another page.

After a warning, or after a pause of five minutes or more, call `doc_inspect` before you use earlier ids. The server cannot
tell a restarted app from one that did not restart.

The control channel has no password: use `--control` only while an agent is driving, as [its page](control-protocol.md) says.

## Keeping files to the folders you grant

`diacraft-cli mcp --headless --automation-read-root DIR --automation-write-root DIR` keeps what the agent's commands read
and write to the folders you name. Each flag may be given more than once, at most 64 times. **A kind you leave out grants
no access of its kind**: a read root alone lets an agent open files and never save one. A folder that is missing is a
mistake in the command line (status 2), and the server does not start.

| Flag | What it grants |
|---|---|
| `--automation-read-root DIR` | Every file a command reads: `file.open`, a template file, a stencil, a picture, a data source, the other drawing of `drawing.compare`, a dictionary and the listing of a My Shapes folder. |
| `--automation-write-root DIR` | Every file a command writes: `file.save`, `file.save_as`, `file.export`, `file.print`, `file.check_compatibility`, `report.export`, a stencil, the results of `drawing.compare`, a master added to My Shapes and an installed dictionary. |

`DIACRAFT_AUTOMATION_READ_ROOT` and `DIACRAFT_AUTOMATION_WRITE_ROOT` give the folders of a kind that has no flag, as a
list written as `PATH` is. They serve a client that takes an environment and no arguments, such as a bundle's `env`.

**How a path is judged.** The server follows the path's `..` and links and compares the real path with the roots part by
part: `/work2` is not inside `/work`. A read checks the handle it opened, and a write is judged again just before the file
is made. A network share or a device path is refused by its text unless a root lies on that share, because asking about
one offers the share your sign-in.

**What the text of a path does not show.**

- A link, a junction or a mapped drive that leads to a share reads as a local path, so the rule for shares does not catch
  it. To compare such a path with the roots, the server follows it, and that asks the share. With no root given, the command
  opens it as it opens any other path.
- Where Windows redirects the Documents folder to a share, a My Shapes folder in it is on that share too. An agent's commands
  cannot use it unless a root lies on that share.

[Gaps](gaps.md) A2, A7 and A8 say what these rules leave open.

**A refusal is in words, and a tool result with `isError`.** It names the rule and the flag, and never the path:
`automation path rejected: the file is outside the folders granted for reading (--automation-read-root)`. A refused command
changes nothing. `initialize`'s `instructions` and the server's first line on standard error name the folders granted.

**What it keeps to, and what it does not.**

- It keeps a session of this process: `--headless`, or the default mode when no app answers.
- **`--connect` with a root flag is an error** (status 2): the app keeps to the roots it was started with
  ([Control protocol](control-protocol.md)), and `ui_inspect` shows them. The default mode with a root flag or variable
  **stops** (status 1) if the app answers: give `--headless`. So does `--connect` with a variable and no flag.
- **A session kept to folders saves no settings.** A change to the editing languages, the proofing options or the custom
  dictionaries stays in memory, and the server says so when it starts.
- The folders are the flags' and the variables' alone: the server ignores the roots a client announces (`roots/list`).
- With neither a flag nor a variable, only a network share or a device path is refused.
- `diacraft-cli run`, `export`, `convert` and `roundtrip` have no roots: they read and write the paths their person types.

**A link's web or mail address opens only by a person's click.** `window.followLink` answers `opened: false` and opens
nothing, unless the app was started with `diacraft --control 7997 --automation-open-links`
([Control protocol](control-protocol.md#opening-web-and-mail-addresses)). No tool turns that on.

## Installing it from a bundle or a directory

A release holds six **MCP bundles** (`.mcpb` files, the [MCP Bundle format](https://github.com/modelcontextprotocol/mcpb)):
`diacraft-mcp-<version>-linux-x86_64.mcpb`, `-linux-aarch64`, `-windows-x64`, `-windows-arm64`, `-macos-arm64` and
`-macos-x86_64`. The format names a system and has no word for a CPU, so take the file that names yours. An app that
installs MCP servers opens the file, and a directory of MCP servers lists it, so the person writes no configuration.

A bundle is a zip of `manifest.json` (format 0.3), `icon.png`, the program `server/diacraft-cli` (`.exe` on Windows) and
the five licence files every download holds. Its manifest starts `diacraft-cli mcp` in the default mode. It holds no
window: install the app from the site to see a drawing.

- **Give a bundle with no folders only to an agent you trust with your files.** Its file commands reach any path the
  server may reach, **unless you keep it to folders** ([above](#keeping-files-to-the-folders-you-grant)). A client that
  takes arguments or an environment can add `--headless --automation-read-root DIR --automation-write-root DIR`, or set
  the two variables. The server connects to nothing but the DiaCraft app on the same computer.
- **The files are not signed.** The macOS program inside is signed ad hoc, as the macOS download's is; the Windows
  program is not signed. Check a bundle against its release's `SHA256SUMS.txt`
  (`sha256sum --check --ignore-missing SHA256SUMS.txt`).
- **The official MCP Registry** (registry.modelcontextprotocol.io) lists the server as `app.diacraft/diacraft`. The file
  `https://diacraft.app/.well-known/mcp-registry-auth` proves the name
  ([The registry's proof of the domain](web-app.md#the-registrys-proof-of-the-domain)). `cargo xtask mcp-server-json` makes
  the entry, and it is published by hand for each release ([Releasing](releasing.md), "Publish the MCP server to the
  registry"). A client tells its six packages apart by file name.

[Gaps](gaps.md) J10 lists what the bundles and the registry's entry leave open.

## The protocol

Newline-delimited JSON-RPC 2.0: a message is a line, and so is a reply. The revision is `2025-06-18`. A client that asks
for `2025-03-26` or `2024-11-05` gets the one it asked for, with the same messages, and one that asks for any other gets
`2025-06-18`. Only these are answered:

| Method | Reply |
|---|---|
| `initialize` | The revision, `{"tools": {"listChanged": false}}` as the only capability, `serverInfo` (`diacraft`) and short instructions. They name the backend, `help.search` and `help.topic`, and the folders a session of this process keeps to. |
| `ping` | `{}` |
| `tools/list` | The tools, below, with their input schemas. |
| `tools/call` | The tool's result. |

Notifications (a message with no `id`) get no reply and never run: a command whose outcome nobody can be told would be an
edit from nowhere. Anything else is `-32601`, method not found. Resources, prompts, completions, logging, progress,
cancellation and subscriptions are not implemented or advertised. The transport is standard input and output only.

### Limits

Everything on the input is untrusted.

| What | Limit | Over it |
|---|---|---|
| A line | 16 MiB, not counting the line ending (`\r\n` or `\n`) | One `-32600` error (`request line longer than …`). The line is read through without being held, none of it runs, and the server goes on with the next. |
| Nesting of JSON | 128 levels (`serde_json`'s limit) | One `-32700` error (`recursion limit exceeded`); the server goes on. |
| A batch | 64 messages | One `-32600` error for the whole batch; none of its messages runs. An empty batch is the same. |
| `command_batch` | 256 steps | A tool error that names the limit, given before any step is looked at; none runs. |

Batches (a JSON array of messages) are accepted for clients older than `2025-06-18`, which removed them. The reply is an
array of the replies there are.

A line of 16 MiB takes about 1.1 to 2 GiB of memory to parse, by the shape of what it holds, one line at a time. The tools
add nothing to that: they move what they were given and never copy it. [Gaps](gaps.md) A3 holds the measures.

A client may send `_meta` in the `params` of a request or a notification, as the
[specification](https://modelcontextprotocol.io/specification/2025-06-18/basic) allows. The server accepts it in any
shape, does not look at it and sends no progress notifications. Anywhere else `_meta` is an unknown key (`-32602`).

### What each kind of bad input gets

Each gets one reply and the server goes on, except that a message that gets none cannot be told anything.

| Input | Reply |
|---|---|
| Text that is not JSON, or not UTF-8 | `-32700` |
| JSON that is not an object (a number, `null`, a string) | `-32600` |
| No `"jsonrpc": "2.0"`, no text `method`, or an `id` that is not a string or a number (`null` included) | `-32600` |
| A key other than `jsonrpc`, `id`, `method` and `params` | `-32602`, naming the key |
| `params` that is not an object | `-32602` |
| An unknown tool, or a `tools/call` without a text `name` or with `arguments` that is not an object | `-32602` |
| A key of `tools/call` other than `name`, `arguments` and `_meta` | `-32602`, naming the key |
| A tool argument the tool does not take | `-32602`, naming the argument and listing the ones it takes |
| An unknown method | `-32601` |
| A bug in the server, caught | `-32603`, and the server goes on |

A key is refused, never ignored, so that a client that misspells `arguments` is told. That holds at the top of a message,
of `tools/call`'s `params` and of a tool's `arguments`. The `params` a tool hands on to a command are the command's to
check: a key it does not take is an `isError` result that names the nearest key it knows.

Text a client sent that an error repeats is escaped first and cut at 64 characters: a control character, a line separator
or a right-to-left override reaches the reply as `\u{1b}`, not as itself.

### Tool errors are results

An error in a tool's own work is the **result** of the call, with `isError: true`, so that the model reads it and corrects
itself. That covers a command that fails or is not enabled, a parameter the command refuses, an argument of the wrong
type, and a bug the server caught in the tool (`internal error in …`). A failed command changes nothing.

A protocol error is a JSON-RPC error. Replies hold no raw U+2028 or U+2029, which some line readers split a line at.

### A session

These are real lines, from the built binary. Keys come out in alphabetical order. The client's lines are marked `>`, the
server's `<`.

```
> {"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"command_run","arguments":{"id":"file.new"}}}
< {"id":1,"jsonrpc":"2.0","result":{"content":[{"text":"{\"history\":{\"redo\":0,\"undo\":0},\"pages\":[{\"background\":false,\"id\":1,\"name\":\"Page-1\"}],\"title\":\"Untitled\",\"version\":1}","type":"text"}],"isError":false}}
> {"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"command_run","arguments":{"id":"page.rename","params":{"id":99,"name":"x"}}}}
< {"id":2,"jsonrpc":"2.0","result":{"content":[{"text":"invalid parameters for `page.rename`: no page has id 99","type":"text"}],"isError":true}}
> {"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"command_run","arguments":{"id":"file.new","bogus":1}}}
< {"error":{"code":-32602,"message":"unknown argument `bogus` for `command_run`; it takes: id, params"},"id":3,"jsonrpc":"2.0"}
```

The second is a tool error (the command refused, `isError`), the third a protocol error (the call itself is malformed, so
nothing ran).

## The tools

A tool's text is compact JSON.

| Tool | Arguments | Result |
|---|---|---|
| `command_list` | `filter` (text in a command's id or label, any case), `enabled_only`, `brief` (leave out the parameter docs) | An array of `{id, label, menu, shortcut, params, enabled, disabled_reason?}`. |
| `command_run` | `id`, `params` (object) | The command's own result. |
| `command_batch` | `steps`: `[{id, params?}]`, at most 256; `label` (the undo step's name) | `{results: […]}`, in order. |
| `doc_inspect` | none | `{title, version, pages: [{id, name, background}], history: {undo, redo}}`, or `isError` when no document is open. `pages` holds the foreground pages first, then the background pages, so page N is the N-th entry. |
| `ui_inspect` | none | The window's state (`ui.inspect`). Needs the app. |
| `ui_screenshot` | `path`: absolute, ending in `.png`, in a folder that exists | `{path, width, height}` once the next frame is written there. Needs the app. |

`command_batch` is the engine's `command.batch`: the steps are one undo step, all or nothing, and a batch that leaves the
drawing as it was is no step. A step that fails undoes the rest, with the settings and the clipboard an earlier step
changed, and the error names it (`batch step 1 (`page.rename`) failed: …`, counting from 0). Every step is checked before
the first runs.

A batch needs a document. It cannot hold another batch, `edit.undo`, `edit.redo`, `file.new`, `file.open`, a command that
writes a file, or `file.check_compatibility`. Nor can it hold a command that changes the person's dictionaries or proofing
settings, or one that switches to another document. `file.check_compatibility` writes nothing, but it makes the file in
memory by the steps of a save, and a batch refuses those.

A command's parameters are described in prose, in the `params` of its listing; the registry does not give a schema. The
[command reference](commands/README.md) lists every command by group, and the page of each group says what each one
does. These are worth knowing first:

- `help.search {query, limit?, topics?, lang?}` finds the commands and help topics for some words, `help.topic {id}` reads
  one topic as Markdown and `help.topics` lists them, with no drawing and no network ([app commands](commands/app.md)).
- `spelling.check_text {text, language?}` proofs a text before an agent writes it ([text commands](commands/text.md)).
  `text.format {ids, language}` sets the language of shapes, `document.language {language}` that of the drawing, and
  `language.at {ids}` reads it. A session with no profile makes drawings in `en-US`.
- `sheet.read`, `sheet.cell` and `sheet.evaluate` read a ShapeSheet and try a formula without writing anything.
  `sheet.set_cell`, `sheet.set_cells`, `sheet.add_row` and `sheet.add_section` change one
  ([ShapeSheet commands](commands/sheet.md)).
- `shape.union`, `shape.offset`, `shape.fit_curve` and the other shape operations, `shape.connection_edges`,
  `shape.connection_points` and `connector.path` ([drawing commands](commands/draw.md)).
- `page.set_routing` and `connector.reverse_ends` ([connector commands](commands/connectors.md)), and the snapping
  commands, such as `shape.move` and `snap.at`, which take `snap` ([shape commands](commands/shapes.md)).

A window's dialog, such as `operations.offsetDialog`, is not in a headless server's `command_list`. A program sends the
number to the command the dialog runs, such as `shape.offset`.

## Files

`file.open` reads, and `file.save`, `file.save_as`, `file.export` and `file.print` write, at any path the server may
reach ([above](#keeping-files-to-the-folders-you-grant)). Whatever the roots, a save refuses a link that does not lead to
the drawing's own file, a name without a drawing extension, a folder, a device and a pipe. `file.export` writes a picture,
a web page, slides or a draw.io copy, never the drawing's own file. `file.print` writes the PDF a printer would be given.

`file.open` reads a file by its own type, not its extension, and says what it read:

| File | `file.open` | Saving it |
|---|---|---|
| `.diacraft`, `.diacraft-stencil`, `.diacraft-template` | `file.variant` is the type, `file.format` the version. | `file.save` writes it. `file.save_as` takes the type from the extension and makes the file written the drawing's own file. |
| `.vsdx`, `.vsdm`, `.vssx`, `.vssm`, `.vstx`, `.vstm` | A drawing, a stencil or a template, as the package says. | `file.save` splices the edit into the file's own bytes. |
| `.odg`, `.otg` | `variant: "odg"`. An `.otg` opens as a drawing made from it, unless `edit_template: true`. | A save to an `.odg` or `.otg` splices the edit into the file's own bytes. |
| `.fodg` | `file.form: "flat"`. | `file.save` writes it back as a flat file, in place. `file.save_as` writes another type and refuses a `.fodg`. |
| draw.io (`.drawio`, `.dio`, `.xml`) | A drawing with no file, `file.variant: "drawio"` and an `imported` report. | `file.save` is refused, as for any drawing with no file. |

A save to another of these types writes the file from the drawing: what the target cannot say rides inside it, and
`carried` says what. `drop_macros` and `drop_objects` leave the macro project and the objects out. A drawing made by
`file.new` is a `.diacraft` drawing. `file.status` answers `{dirty, has_file, format, variant, kind}`.

A change a writer cannot write is a refused save: an `isError` result in the writer's words, nothing written, and the
drawing in the session as it was. The words say the way out, mostly "Undo the change (edit.undo) to save". A macro
project is refused for a VSDX type that allows none, in words that name `.vsdm`.

**What a save checked.** A save written from the drawing, or spliced into its own file, reads the file back and lists
in `checked` each class that differs, with its count. `file.check_compatibility {path, drop_macros, drop_objects, force}`
answers what a `file.save_as` of `path` would carry and lose, and writes nothing. [The `.diacraft` format](diacraft-format.md)
describes both answers.

**The trip through `.diacraft`** that `diacraft-cli roundtrip FILE --out PATH --via diacraft` makes ([command line](cli.md))
is two sessions here. One `mcp` process opens the file and saves a `.diacraft`; a second opens that and saves the output
in the first format. The command line's `compare --content` judges the trip, and no MCP tool does.

**An import** opens as a drawing with no file and nothing to undo, `file.new_from_import: true` and an `imported` report:
`{name, notes: [{class, count, cases}], routed, left_unrouted}`. `notes` counts, by class, what was drawn plainly,
approximated or left out. A file the reader cannot take is an `isError` result that names a class and no path, and the
open drawing stays as it was.

```json
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"command_run","arguments":{"id":"file.open","params":{"path":"/work/flow.drawio"}}}}
```

Then `command_run` of `file.save_as {path: "/work/flow.diacraft"}` converts it. The other imports:

| File | Names | `file.variant` | `file.form` |
|---|---|---|---|
| Scene JSON, or saved clipboard JSON | read by contents | `excalidraw` | `scene` or `clipboard` |
| Graphviz DOT | `.dot`, `.gv` | `dot` | `text` |
| GraphML, a page for each graph | `.graphml` | `graphml` | `text` |
| BPMN 2.0 | `.bpmn` | `bpmn` | `xml` |
| Mermaid flowchart | `.mmd`, `.mermaid` | `mermaid` | `text` |

No tool writes DOT, GraphML, BPMN or Mermaid. `file.save_as` or `file.export` with an `.excalidraw` name writes one page
as a scene, and `edit.copy_excalidraw {ids}` answers a scene as clipboard text in `text`
([Scene JSON import](scene-json-import.md)). A `command_batch` cannot open a drawing, because opening replaces the session.

## When the app does not answer

A call to the app can fail in ways that matter to what is done next, and the error says which:

| The error says | What it means |
|---|---|
| `nothing was sent` | The request did not leave: the app is not reachable, something else answers, or the request is over the app's 4 MiB line. Try again. |
| `nothing was run` | The app refused the line (too many connections, for one) and ran nothing. Try again. |
| `may have completed` | The request was, or may have been, sent and no usable answer came: a closed connection, no answer within 90 seconds, a reply for another request, or a reply over 16 MiB. Look at the document before trying again. |

A request has one budget of 90 seconds, for sending it and waiting for the reply together; the app gives up on a request
after 60. One budget stops a program that reads or answers a byte at a time from holding the server, which handles one
request at a time. A request of 4 MiB is the most the app reads.

## Logs

Standard output carries the protocol and nothing else. Log records go to standard error, and so does the line the server
prints when it starts, which names its backend. `RUST_LOG` sets the level (`off`, `error`, `warn`, `info`, `debug`,
`trace`; `warn` by default). No colour option or variable changes what the server writes
([Command line](cli.md), "Help, colour and the terminal").
