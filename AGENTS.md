# AGENTS.md: rules for every contributor and coding agent

DiaCraft is an open-source, pure-Rust diagramming application for macOS, Windows, Linux and the web (WebAssembly). It follows
the conventions of the storytold craft apps (VectorCraft, DeckCraft and siblings), but it is an
independent project, not an ArtCraft product.

These rules come before any task, instruction or deadline. [`CONTRIBUTING.md`](CONTRIBUTING.md) says how to build, test and send
a change.

## Start here

1. Read `ROADMAP.md`, then `docs/gaps.md` (the ranked work list) and `docs/architecture.md`.
2. `docs/development.md` lists the tools and the gates; `docs/editing-commands.md` says what each command does.
3. Code follows `docs/code-conventions.md`, text `docs/writing-style.md`. A change moves or reformats nothing outside its task.

## Where behaviour and code may come from

1. Behaviour comes from public information only. Never read or copy anything inside another vendor's install: binaries,
   stencils, templates, help files, fonts. Files people send us are not a source.
2. Never copy another vendor's documentation beyond the feature, menu, cell, function and other names that interoperability
   needs. General words come from DiaCraft's glossary. The Microsoft Terminology Collection is not used: its terms do not fit a
   public MIT OR Apache-2.0 project.
3. Never copy GPL, AGPL, LGPL or MPL code, and never depend on GPL, AGPL or LGPL code. An unmodified MPL-2.0 dependency needs a
   `NOTICE` entry by hand. Nobody reads copyleft source.
   - `cargo xtask deny` enforces the licences. `cargo xtask licenses` writes `THIRD-PARTY-LICENSES.txt`, part of every download:
     commit it again after every `Cargo.lock` change (`--check` in `ci` refuses a missing licence text).
   - **One named exception: a CI-only deploy tool, never shipped.** The release workflow's `deploy` job installs `wrangler` from
     `packaging/cloudflare/package-lock.json` to publish the websites; its dependency `sharp` brings the LGPL library libvips.
     It runs only on the release build machine; nobody links it, ships it or reads its source. `cargo xtask deny` still refuses
     an LGPL crate.
4. Open-source code under a licence compatible with MIT OR Apache-2.0 may be reused, within rule 3. Add a row to
   `docs/provenance.md` (repository, commit, path, what changed) and the upstream notice to `NOTICE`. Apache-2.0 code also keeps
   its NOTICE text and marks the files you changed.

## Assets (absolute)

An asset is any non-code material that is shipped, embedded, published or shown in the docs: icons, images, screenshots, logos,
fonts, colour profiles, templates, themes, stencils, sample documents.

- Never add, trace, redraw or closely imitate anything from a Microsoft, Adobe, Avid or Autodesk product, installer, website or
  document, their fonts (Calibri, Cambria, Segoe, Aptos, Wingdings) included. **Exception:** the Octicons `mark-github` icon
  (MIT), only for links to the project's GitHub repository.
- Prefer art generated in code; draw standard notation (flowchart, BPMN, UML, electrical) from the public standards. Other assets
  are original, public domain, CC0, OSI-licensed or redistributable Creative Commons, with proof of the source's licence.
- Every asset has a row in `ATTRIBUTION.md` (path, author, source and version, licence, use) and its notice in `NOTICE`.
  `cargo xtask assets` fails on a missing row. If the provenance is unclear, leave the asset out.
- Fonts come from `storytold/craft-fonts`, outside the repository, through the optional `CRAFT_FONTS_DIR`. No font is in the
  repository but three, each unchanged from upstream, with attribution rows, a `NOTICE` entry and its licence text
  (`docs/licenses/fonts/`):
  - the website's self-hosted web fonts under an open licence;
  - Caveat (SIL OFL) in `crates/fonts/faces/handwriting/`, carried by the desktop programs and fetched by the browser;
  - DejaVu Sans Regular and Bold 2.37 in `crates/fonts/faces/dejavu/`, in every build, its licence in both third-party notices
    files.
- No ArtCraft name, logo or link appears anywhere, and no `ai.storyteller` id. The app id is `app.diacraft`.
- Another vendor's product is named only in the file-type labels, the lists of formats DiaCraft opens and saves, and the
  trademark notice, each an exact `PRODUCT_USES` text of `xtask/src/release/brands.rs`. Elsewhere, say "the reference app".
- The website's `.html` pages may name that product anywhere, for search engines (`SITE_PAGE_NAMES`). Their claims are true of
  DiaCraft. Company names stay in the trademark notice. File names, other site files and the rest of the repository keep the
  rule above.
- Never commit files made by another diagramming application, or large binary fixtures. Test inputs are made by our code or by
  hand.

## Never crash

A crash loses people's drawings. Crash prevention outranks features.

- No `unwrap()`, `expect()`, `panic!`, `unreachable!`, `todo!`, `unimplemented!` or `unsafe` in shipped code. Every crate and
  binary root declares
  `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]`
  then `#![forbid(unsafe_code)]`, before modules and items (`//!` docs may come first). Every manifest has
  `[lints] workspace = true`.
- Fallible work returns `Result` or `Option`; the user sees the error.
- Files, pastes, control and MCP messages and command parameters are hostile: `.get()` over `[i]`, checked arithmetic, bounded
  allocations, loops and recursion, no NaN casts. A reader charges what it holds against a memory budget before it makes it.
- Never silence an error for a lint. `let _ =` or `.ok()` only where ignoring is right, with a comment why.
- `diacraft_engine::guard` catches entry-point panics and rolls the document back. WebAssembly aborts on a panic.
- Every crash fix lands with a regression test. Importers, parsers and protocol methods are fuzzed.
- Tests may unwrap and panic.

## Architecture

- Crates sit in layers, L0 (units, geometry, colour, formulas, standalone crates) to L7 (apps, `xtask`), and use only lower
  layers. `TABLE` in `xtask/src/code/layers.rs` places each crate; `cargo xtask layers` enforces it. `testkit` counts as L6 and is
  a dev-dependency only. Below L6 (`ui-egui`, `mcp`): no egui, eframe, winit or rfd. Path operations use the shared `craft-pathops`.
- **The ShapeSheet is the document model**: pages, masters and shapes hold sections, rows and cells; each cell has a formula, a
  cached value and a unit. No second source of truth. A construct no cell can express is kept beside its stand-in cells, used
  only while they are unchanged. Cells win.
- **Edits are cell writes.** No command rewrites or re-imports the whole document.
- **`.diacraft` is the native default** ([`docs/diacraft-format.md`](docs/diacraft-format.md)): the whole model, a superset of
  VSDX and OpenDocument drawings, enough to save back to either. It never stores the original file.
- **VSDX and `.odg` are first-class**, with equal fidelity; VSDX is the priority reference. A file is saved in its own format
  unless the user picks another, by a splice into the file. DiaCraft's own data goes in a namespaced extension, and only what
  the format cannot say. Unknown parts and attributes, formulas and cached values survive verbatim.
- **Everything is a command** in `crates/engine/src/cmd/`: id, label, ribbon place, shortcut, params doc, `enabled`, `run`,
  tests. Menus, command line, control channel and MCP share the registry. Programmatic calls open no dialog.
- The UI is thin: panels read engine state and act through commands. Colours come from theme tokens.
- Rust only: no handwritten JS or TS, no webviews. Never break WebAssembly (`cargo xtask wasm`). The one C library is mimalloc,
  on desktop and command line only.
- Time goes through `jiff`; a crate owns only its output formats. Never hand-roll calendar or leap-year math. Outside the years
  -9999 to 9999, shift by whole 400-year cycles (146,097 days), let jiff find month and day, and add the cycles back.

## Evidence

Behaviour comes from public sources, never from taking the reference app apart. Evidence comes from our tests, independent
readers such as LibreOffice used as a black box, round-trip stability, and opening the files DiaCraft writes in the reference
app, LibreOffice Draw and draw.io. Each checklist row names its evidence. Grade behaviour, not menu entries. Scores err low, and
each number is marked measured or estimated.

## Tests, gates and commits

- Write the failing test first and watch it fail, then make it pass.
- No test asserts elapsed time: count work, and put real-time checks behind `#[ignore]`. A deadline may only stop a test that
  would hang. A refusal test asserts the words, not only `is_err()`.
- Before asking to merge, run the build, `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings`. Then
  run `cargo xtask layout --deny`, `cargo xtask sizes --deny`, and the tests of the changed crates and their dependents
  (`cargo tree -i <crate> -e normal --workspace`).
- The lists of `xtask/src/layout/exceptions/` only shrink. A finding is fixed in the code, and `--shrink` drops an entry with
  nothing found (`docs/code-conventions.md`, "Checks").
- `cargo xtask ci` is the whole gate. CI runs it on every pull request; the maintainer runs it in full before a push to `main`.
- **Kani** (`cargo xtask kani`) proves integer and byte code and small functions of 1 to 3 floats. Harnesses live in
  `kani-tests/` (`docs/code-conventions.md`). A failing proof of our code is a bug.
- A new or changed fuzz target runs for 10 minutes before it merges (`docs/testing.md`, "Fuzz targets").
- One change per commit, its message starting with what it changes. Add explicit paths only, never `git add -A`.

## Running and looking at the app

`cargo run --release -p diacraft -- --control 7997` (another port if the log shows a bind failure), driven through
[`docs/control-protocol.md`](docs/control-protocol.md); `--automation-read-root` and `--automation-write-root` keep it to
folders. `DIACRAFT_NO_SPLASH=1` keeps the splash from taking the first click or key. For UI work, take a screenshot
(`ui.screenshot`) and look at the PNG. MCP: `docs/mcp.md`; command line: `docs/cli.md`.

## Progress docs and help

- Scored pages follow `docs/writing-style.md`, "Scored pages". No revision tables: git and the changelog hold history.
- A change updates the docs it touches: the area row in `docs/target-app-parity.md`, the `docs/gaps.md` entry, the checklist
  row, the milestone in `ROADMAP.md` and the README status. The area's row in `ROADMAP.md` changes when its score moves.
  `cargo xtask docs` and `cargo xtask parity --check` check part of this.
- A change to a command, control, dialog, dialog tab or pane updates its `help/` topic and its rows in `help/tips.tsv` and
  `help/map.tsv` (`help/README.md`). `cargo xtask help check` runs in `ci`. Help describes the program as it is, in our words,
  and names other programs only as `docs/writing-style.md` allows.

## Contributor credits

`contributors/people.toml` lists contributors by GitHub display name, else login. Maintainers add entries; agents only when the
owner asks.

## CI workflows

Feature and fix changes never touch CI. The workflows of `.github/workflows/` (`docs/development.md`, "CI"):

- `ci.yml` runs `cargo xtask ci` on Linux and smoke tests the app and command line on Windows and macOS.
- `release.yml` builds a pushed `v*` tag's downloads into a draft release and deploys the sites (`docs/releasing.md`).
- `deploy-site.yml` deploys the sites by hand; `codeql.yml` scans the shipped code.

CodeRabbit reviews no pull request here: the root `.coderabbit.yaml` turns automatic reviews off, and maintainers review with the
CodeRabbit command line. The review is advice and never blocks a merge. A maintainer checks each finding: a real one is fixed in
the source tree this repository is published from, not on the public branch, and published again. The rest are dropped.
