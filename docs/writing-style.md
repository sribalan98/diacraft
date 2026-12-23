# How DiaCraft writes

Say the point first, in plain words, then stop. Detail goes to the one page that owns it.

Every page follows this guide. [`help/README.md`](../help/README.md) adds the format of help topics.

## 1. Know the reader

Each page has one kind of reader. The kind sets the limits, counted in words.

| Kind | Pages | Sentence | Paragraph or list item | Table cell |
|---|---|---|---|---|
| Plain | `README.md`, `ROADMAP.md`, `SECURITY.md`, `CONTRIBUTING.md`, `docs/stencils.md`, the website, help topics, release notes | aim for 20; never over 30 | 60, at most 4 sentences | 25 |
| Tooltip | `help/tips.tsv` | aim for 20 | 1 or 2 sentences, 200 characters | none |
| Reference | `docs/cli.md`, `docs/mcp.md`, `docs/scene-json-import.md` | aim for 25; never over 40 | 80 | 40 |
| Status | `docs/gaps.md`, the `*-parity.md` and `parity-*.md` pages | aim for 25; never over 40 | 80 | 40; evidence cells 80, with links |
| Contributor | the other pages of `docs/`, `help/README.md`, `i18n/README.md` | aim for 25; never over 40 | 100 | 60 |
| Low-level | `docs/architecture.md`, `docs/control-protocol.md`, `docs/diacraft-format.md`, `docs/recalculation.md`, `docs/editing-commands.md`, `docs/commands/`, `docs/testing.md`, `docs/proofs.md`, `docs/design/`, crate READMEs after their first paragraph | never over 40 | 150 | 80 |

The agent rules (`AGENTS.md`) and the records (`ATTRIBUTION.md`, `docs/provenance.md`) take the contributor limits. `xtask/src/pages/docs_check/style/kind.rs` gives the kind of every path.

Low-level pages may carry exact detail: field names, limits, byte layouts, code paths and spec ids. Every other rule here still applies to them.

A crate README opens with one plain paragraph: what the crate does and who uses it.

## 2. Shape the text

- **Point first.** The first sentence of a page, a section and a paragraph says what the reader gets. A condition comes before its instruction: "To delete a page, ...".
- **One idea per paragraph.** A new idea starts a new paragraph.
- **One fact per sentence.** No parenthesis inside a parenthesis. No chains of semicolons. If a sentence needs "and" three times, make a list.
- **Lists and tables over prose.** Three or more parallel items make a list. Options, parameters, limits and file types make a table.
- **Headings say the point.** A task is a verb ("Put shapes on a layer"). A concept is a noun phrase ("Layers"). Use sentence case.
- **Keep the grammar whole.** Short is not broken. Keep articles, verbs and subjects.
- **Exceptions go last, or go to the owner page.** A plain page names the rule and links the edge cases.

## 3. Choose the words

Use the reader's words, and the same word for the same thing every time.

| Write | Not |
|---|---|
| drawing | document, model (in user text) |
| shape, connector, page, stencil, master | object, entity, node |
| open, save, export | read, write, serialize (in user text) |
| the command line (`diacraft-cli`) | the CLI binary |
| DiaCraft | the engine, the registry, the model writer (in user text) |
| VSDX drawing, OpenDocument drawing | package, OPC, ODF parts (in user text) |
| "does not do X" | "does not do X yet" (the roadmap says when; a help topic repeats the control's tip, "not available yet") |

Leave out:

- **Time words in reference, status and low-level text**: now, no longer, since, yet, currently, new. They go stale.
- **Internal ids on plain, reference and status pages**: the ids of tasks, decisions, findings and spec rules, commit hashes, and quotes with a date. A crate path belongs on contributor and low-level pages only.
- **Project tics**: "its own", "the one", "as it is".
- **Filler**: please, simply, just, easily, very, note that, in order to.

**The terms of the reference app are fine.** ShapeSheet, master, stencil, Shape Data, Data Graphics, KeyTips and cell names are the reader's own words. Explain a cell name once in a help topic.

**Naming another product.** [`AGENTS.md`](../AGENTS.md), "Assets", says where the reference product's name may stand: file-type labels, the lists of formats, the trademark notice and the website's pages. Elsewhere name the file type ("VSDX drawings") or say "the reference app". The exact texts are `PRODUCT_USES` in `xtask/src/release/brands.rs`.

**Other programs in help topics.** A topic may name a program, or speak of "another program", where the reader hands something over: a file opened or saved, the clipboard, or a file that something else changed.

- Name only Excalidraw, LibreOffice Draw, draw.io and the reference app. The names of draw.io and the reference app stand only in the `PRODUCT_USES` texts; `cargo xtask brands` refuses them anywhere else.
- Every other program is "another program". A name also stands where it is part of a format's name ("Graphviz DOT file").
- Say what DiaCraft reads, and what it puts in the file or on the clipboard.
- You may warn that another program can drop or change that data. Say nothing more about how another program behaves: nobody tests that for every release.

| Write | Not |
|---|---|
| Paste the shapes in Excalidraw. | Paste the shapes in another program. |
| An `.odg` file holds the pattern as a picture of its tile. | Other programs show the pattern as a picture of its tile. |
| DiaCraft keeps the extra backgrounds in its own data. Another program that saves the file may drop them. | LibreOffice does not keep them when it saves the drawing again. |

## 4. Keep history out

Git and the changelog (`site/changelog.html`) hold history. A page says what is true today.

- No page has a revision table, a dated log or a list of its changes.
- Text about one release after another stands in the changelog only.
- A status cell gives the state. It does not tell how the state came about ("was ...", "after the fix of ...").

## 5. Scored pages

`ROADMAP.md`, `docs/gaps.md` and the parity pages give scores. `SCORED` in `xtask/src/pages/docs_check.rs` lists them.

- **Status line.** A scored page has one line under its H1: `> **Last reviewed:** YYYY-MM-DD`. The date moves when the scores are checked against evidence again, not on every edit. The line holds the date and nothing else. Other pages have no status line.
- **Target.** The opening paragraph says what the page measures against.
- **Numbers.** Every headline number has a kind: `measured (source)` or `estimated (method)`. Scores err low. Grade by behaviour, not by whether a menu item exists.
- **Checklist rows.** A row is `| Area | Feature | P0/P1/P2 | D/P/M |`. D counts 1.0, P 0.5 and M 0. Priorities weigh 3, 2 and 1.
- **Honesty.** A scored page states that the reference app was never taken apart. What it does comes from public documentation and public sample files. The files DiaCraft writes are tested by opening them in the reference app, LibreOffice Draw and draw.io. A claim about how the reference app behaves stays marked unverified until research has observed it.

## 6. One fact, one page

A fact that changes lives on one page. Other pages link to it or use a generated value. When the fact changes, change it on its owner page.

| Fact | Owner page |
|---|---|
| Counts of stencils, masters and templates | `docs/stencils.md`, generated from the stencil index; `ROADMAP.md` and `README.md` show its line |
| Count of commands | the index of `docs/commands/`, generated from the command registry |
| Count of Kani proofs; the Kani version | `docs/proofs.md` |
| Counts of tests and fuzz targets | `docs/testing.md` |
| Rust version; the steps of the gate | `docs/development.md` |
| Size budget of the web build | `docs/web-app.md` |
| Measured size of the web build | `docs/hardware-parity.md` |
| Downloads and system needs | the website's download section, for users; `docs/releasing.md`, for builders |
| File types that DiaCraft opens and saves | the help topic `guides/file-formats.md`, for users; `docs/file-format-parity.md`, for the status |
| Release history | `site/changelog.html` (the help's What's New topic is made from it) |
| What a command does | `docs/commands/`; `docs/cli.md`, `docs/mcp.md` and `docs/control-protocol.md` say only how to call it |
| The rules of a scored page | this page, section 5 |

## 7. What is checked

| Check | What it holds |
|---|---|
| `cargo xtask docs` | in `ROADMAP.md` and the pages directly in `docs/`, the status lines of section 5 and no table row twice; the style of every Markdown page (below); the harness table of `docs/proofs.md` |
| `cargo xtask help check` | the format of help topics, tooltips and help tables, and their links; a tooltip of at most 400 characters |
| `cargo xtask brands` | the names of products |
| `cargo xtask site` | the website's links, metadata and generated parts |

The style part of `cargo xtask docs` measures each sentence, paragraph, list item and table cell against the limits of the page's kind. It also finds ids on plain, reference and status pages; time words on reference, status and low-level pages; and a parenthesis inside a parenthesis on plain pages. Outside the release notes it finds a history heading, a table of dated rows and, except on low-level pages, a line that starts "Since 0.".

The style part skips a generated block, from a line that starts `<!-- generated:` to the line `<!-- end generated -->`. A tool writes that text, and the tool's own check holds it. A generated block with no end is an error on every page.

A finding is an error. `xtask/src/pages/docs_check/held-back.txt` lists the pages, or folders ending in `/`, whose findings only warn, each with a tab and its reason. A folder row does not cover a `README.md` below it. A row with no finding left is an error, so the list only shrinks. The check finds only what this section names. Read your text against the rest: the "aim for" lengths, the four sentences of a plain paragraph, the tooltip limit of 200 characters, "no longer", project tics, filler and the words of the website.

## Sources

Read on 2026-12-11:

- Google developer documentation style guide. [Paragraph structure](https://developers.google.com/style/paragraph-structure): "avoid walls of text", and the most important information first. [Sentence structure](https://developers.google.com/style/sentence-structure): a condition before its instruction. [Headings](https://developers.google.com/style/headings): sentence case, a bare infinitive for a task. [Voice and tone](https://developers.google.com/style/tone): no jargon, no "please note".
- [ASD-STE100 Simplified Technical English](https://en.wikipedia.org/wiki/Simplified_Technical_English), as Wikipedia sums it up. At most 20 words in a procedure sentence and 25 in a descriptive one. One topic per paragraph, at most six sentences. No articles, verbs or subjects left out to make text shorter.
