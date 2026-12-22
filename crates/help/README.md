# diacraft-help

`diacraft-help` shows an app's own help with no network. It reads a small Markdown format, translates the help, ranks commands and
topics for a search, and checks which web addresses a help link may open.

The tests and the help checker use the same parser as the app. The crate names no app: what belongs to the app that uses it is
one file, [`src/host.rs`](src/host.rs). It is built inside DiaCraft and shaped to move to the shared craft libraries as
`craft-help` with no change to its logic. It depends on `icu_normalizer` and `icu_properties` alone, has no TOML, serde, logging
or network code, `forbid`s `unsafe`, and builds for the browser (`wasm32`).

## What is in it

| Module | What it holds |
|---|---|
| `md` | **Help Markdown.** `parse` reads a topic: a header, headings, paragraphs, two-level lists, a note, a code block, a table and a picture. A broken rule is a `Problem` with its line, and the topic still reads. |
| `header` | The header of a topic: `id`, `title`, `summary`, `keywords`, `unlisted`, `aliases` (the ids of topics merged into it, which still open it), and the fields only a website reads (`site`, `path`, `description`, `seo_title`, `picture`). |
| `catalog` | **Help catalogs**: one language's translations of a topic's segments, and `translate`, which puts them in. A translation that breaks Help Markdown, or changes a link, a key or a code span, is skipped. `pack` makes the one file a browser fetches for a language. |
| `fold` | Folding for matching: the language's own lower case (with the Turkish pairs of i), marks dropped, white space collapsed, and `cut_query`. |
| `rank` | `rank` orders commands for a query. Every query word must start a word of the label, the place or a keyword, in the display language or English. No fuzzy matching. |
| `index` | `TopicIndex`: a search over topics by title, headings, keywords, summary and body, in that order of weight. |
| `tables` | The three tables of a help tree: tips for each control and command, the map from each place of the window to its topic, and the sections of the help home. |
| `url` | `allowed`, which of the host's sites a link may open, and `feedback_url`, an issue page with a body filled in. |
| `chord` | The keys a help text names (`Cmd+Shift+Z`), read and shown the way each platform writes them. |
| `nav` | `History`, the places a person has been to, and `next_row`, the movement between the rows of a list. |
| `host` | The host's values: the sites a link may open, the repository of the feedback page, where the help tree is. |
| `Bundle` | A help tree read for use. `embedded()` is the tree built in: the whole tree on a desktop target, only the tables on `wasm32`. `from_parts` builds one from text the caller has. |

## Limits

Every size is a named constant in `src/lib.rs`, the same for every path a text arrives by. A text past one is refused whole or cut
as the table says, with a problem that names the line. Parsing is linear in the bytes of a topic, with no backtracking.

| Limit | Value | Past it |
|---|---|---|
| A topic, a language's topics together, topics in a bundle | 256 KiB, 4 MiB, 1,000 | refused, refused, the rest ignored |
| A line, a header | 16 KiB, 8 KiB | the topic is refused |
| Aliases of a topic | 32 | the rest are dropped |
| Blocks in a topic, spans in a run of text | 4,000, 512 | the rest is dropped |
| Levels of a list, a table | 2, 6 columns by 60 rows | flattened, the extra cut |
| A link's target | 512 bytes | the link is shown as its text |
| A query | 255 characters, 16 words | cut |
| Candidates scored, rows of the search list, topics returned | 2,000, 5 commands and 5 drawings and 1 help row, 50 | the rest are not looked at |
| Words in an index | 400,000 | the rest are not indexed |
| Places in a history | 64 | the oldest is dropped |
| Rows of the tips table and of the map, a description, keywords | 5,000 each, 400 characters, 32 | the row or the rest is skipped |
| A catalog, its rows, a row | 2 MiB, 20,000, 16 KiB | refused, the rest skipped, the row skipped |
| The body of a feedback address | 1,500 bytes, percent-encoded | cut between characters |

## What it never does

It never panics: a lint denies `unwrap`, `expect` and the panicking macros in the crate. It never opens a file or a connection at
run time; the build script reads the help tree once. It never follows a link and never runs a command: a link names a place, and
the app decides what to do with it.

## Using it

An app changes `src/host.rs` and writes its help as the README of its help tree says. DiaCraft's checker, `cargo xtask help
check`, reads the same files with the same parser and fails on any problem.

## Tests

Every cap has a counted test with an ignored timed twin. Four fuzz targets are in `fuzz/`: `help_markdown`, `help_catalog`,
`help_query` and `help_tables`.
