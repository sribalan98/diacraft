# Development

Read [`AGENTS.md`](../AGENTS.md) first: it binds every contributor. [Code conventions](code-conventions.md) says where new code goes, and [How DiaCraft writes](writing-style.md) how new text reads.

This page is the guide: the tools, the build, the checks, the gate and CI. [Testing](testing.md) says how DiaCraft is tested, [Proofs](proofs.md) how it is proved, and [Architecture](architecture.md) how it is built.

## Tools

| Tool | Version | Needed for |
|---|---|---|
| Rust | 1.95 or newer (the workspace's `rust-version`); CI uses 1.100.1 | everything |
| `wasm32-unknown-unknown` target | `rustup target add wasm32-unknown-unknown` | the `wasm` step and the web build |
| cargo-nextest | 0.9.152: `cargo install cargo-nextest --locked --version 0.9.152` | the tests |
| cargo-deny | `cargo install cargo-deny --locked`; CI uses 0.22.2 | the `deny` step |
| trunk | 0.22.2: `cargo install --locked trunk@0.22.2` | the web build (`cargo xtask site --web`), optional |
| wasm-opt | 0.133.0: `cargo install --locked wasm-opt@0.133.0` (binaryen 133, which `apps/diacraft-web/Trunk.toml` names) | the web build, optional |
| Kani | 0.68.0, see [Proofs](proofs.md) | the proofs, optional |
| A C compiler | `cc` or `clang` on Linux, the Xcode command line tools on macOS, the MSVC build tools on Windows | the desktop app and the command line, whose mimalloc allocator is built from C |

Trunk reads the `wasm-bindgen` version from `Cargo.lock`. It downloads that program when the `PATH` has none of that version.

Linux builds also need the usual window-system development packages. The `PACKAGES` list of `.github/workflows/ci.yml` names them.

Never build under `/tmp`. A target folder reaches about 30 GB.

## Editors

Tests stand in three folders at the root of the repository:

- `unit-tests/`: the unit tests of each source file.
- `integration-tests/`: the integration tests of each crate.
- `kani-tests/`: the Kani proofs. They stay inactive in the editor, as only `cargo kani` compiles them.

rust-analyzer analyzes these folders only with its `vfs.extraIncludes` setting. Without it, each `mod tests;` line shows error E0583 (unresolved module). Cargo builds and runs the tests either way.

**VS Code** needs nothing more: `.vscode/settings.json` sets it. The workspace must be trusted. In a multi-root workspace, it works only when your checkout is the first folder.

**Other editors** (Helix, Neovim, Zed) need the setting once, in your own editor settings. Put this in the initialization options of rust-analyzer, with the absolute paths of your checkout:

```json
{"vfs": {"extraIncludes": [
  "/path/to/diacraft/unit-tests",
  "/path/to/diacraft/integration-tests",
  "/path/to/diacraft/kani-tests"
]}}
```

If your editor also sends rust-analyzer settings, put the list there too: the settings replace the options. A `rust-analyzer.toml` in the project does not apply the setting.

## Build and run

- `cargo run --release -p diacraft -- --control 7997` runs the app with its control channel. See [`control-protocol.md`](control-protocol.md).
- `cargo run -p diacraft-cli -- mcp` runs the MCP server. See [`mcp.md`](mcp.md) and [`cli.md`](cli.md).
- A development build of the desktop app, the command line or the MCP server needs the stencil files. Run `cargo xtask stencils` once after the build: it puts them beside the program (`target/debug/stencils/`). Or name their folder in `DIACRAFT_STENCILS_DIR`.
- A build needs no language data. `CRAFT_I18N_DIR`, the absolute path of a checkout of craft-i18n, builds the English dictionaries in; without it, English reads the built-in word list. A release sets it with `CRAFT_I18N_REQUIRED=1` ([`releasing.md`](releasing.md)).
- A desktop package needs the language packs beside its programs: `bash packaging/language-packs.sh fetch target/release/language-packs` lays out those of `packaging/language-packs.txt`. Without them, the spelling check reads the person's and the system's dictionaries. [`testing.md`](testing.md), "The language packs", has their test.

A run or a test that must leave the person's files alone sets these variables:

| Variable | Effect | Who sets it |
|---|---|---|
| `DIACRAFT_NO_PREFS` | any value, the empty text too: the settings open in memory, nothing is read or written, and the log has no file | every test or script that starts `diacraft`, `diacraft-cli run` or `diacraft-cli mcp` as a process |
| `DIACRAFT_CONFIG_DIR` | the folder of the settings and of the log; set and empty, the same as `DIACRAFT_NO_PREFS` | a test that needs a profile of its own |
| `DIACRAFT_NO_SPLASH` | any value: no start-up splash | a script that drives the window by clicks or keys, whose first click or Escape would close the splash and do nothing else |
| `DIACRAFT_NO_ERROR_BOX` | any value: a start that fails shows no message box | a test or script that starts the program on a machine with a screen |
| `DIACRAFT_THREADS` | a whole number from 1 to 64: the threads of a frame, a save and an open; 1 makes no thread | a test or a measurement |
| `DIACRAFT_STENCILS_DIR` | the folder of the stencil files | a development build |
| `DIACRAFT_LANGUAGE_PACKS_DIR` | the folder of the language packs, read before the folders beside the program | a command line away from DiaCraft.app, and the test of the packs ([testing](testing.md)) |

[Architecture](architecture.md) says what each of these does in the program.

## The gate

`cargo xtask ci` runs the steps of the table below, in its order. It stops at the first failure and prints a `CI summary:` block. `cargo xtask ci --list` prints the names of the steps and runs none.

The full gate runs after every three features, and `cargo xtask kani` runs beside it as a separate step. Before a task asks to merge, it runs only the targeted checks ([`AGENTS.md`](../AGENTS.md), "Quality gates and commits"). `cargo xtask help` lists every command with its flags.

| Step | What it checks |
|---|---|
| fmt | `cargo fmt --all -- --check` |
| layout --deny | Tests and proofs sit at their mirror paths, logic files hold no test code, a file holds one object, and items are in order. A finding that no list of `xtask/src/layout/exceptions/` holds fails it, as does a stale or unreasoned entry ([Code conventions](code-conventions.md), "Checks"), or a `.config/nextest.toml` filter term that matches no test. |
| sizes --deny | No logic file over 600 lines, no test file over 1,000 and no source folder over 25 `.rs` files, except those the lists hold. An entry for a file or folder that is within its limit fails the step. |
| clippy | `cargo clippy --workspace --all-targets --keep-going -- -D warnings`, with the lints of the root `Cargo.toml` and the limits of `clippy.toml` ([Code conventions](code-conventions.md), "Checks"). |
| fuzz check | Every fuzz crate compiles. [Testing](testing.md), "Fuzz targets", says how. |
| kani check | Every harness compiles (`cargo kani --only-codegen`). It is skipped on a machine without Kani 0.68.0. [Proofs](proofs.md) says more. |
| test | The workspace's tests under nextest (`cargo xtask test`). |
| doctest | The doctests. |
| assets | Every asset file has its row in `ATTRIBUTION.md`, and every Rust file a row names exists. |
| brands | Text a person reads names no other vendor's product, outside the lines `xtask/src/release/brands.rs` lists. An entry of those lists for a file that is gone fails too. |
| docs | The status lines of the scored pages, repeated table rows, the style of every page, and the harness table of [Proofs](proofs.md). |
| help check | The help tree against the rules of its format, then the website's help pages against their topics. `help/README.md` says how to write a topic. |
| commands --check | The command tables of `docs/commands/` against the code. |
| i18n | The words of the ribbon and of Options, Language that can be translated: `i18n/app/source.tsv` is what the lookup macros make, and no word of the ribbon stands outside one. |
| site | The website in `site/`: links, images, metadata, hosts, names, page weight, the content security policy and `_headers`. |
| deny | `cargo deny check licenses bans sources`, then `advisories` (below). |
| licenses --check | The two licence lists are what the lock gives (below). |
| parity --check | The summary of `docs/parity-checklist.md` is what its rows give. |
| layers | No crate depends on one of a higher layer, and the crate table of [Architecture](architecture.md) is up to date. |
| stencils --check | Two runs of the stencil generator give the same bytes, and the committed index, the stencil list and the count line are what they wrote. |
| previews --check | Each picture of a template is what its recipe draws. |
| wasm | `cargo clippy -D warnings` for `wasm32-unknown-unknown` on the crates of layer 5 or lower, the window and the web app. |

**The deny step.** A RustSec vulnerability, or an unmaintained, unsound or yanked crate that `deny.toml` does not ignore, fails the step. A crate that turns unmaintained fails until someone reads it and adds an `ignore` entry to `deny.toml`, with the day and what blocks the fix. When the fetch of the database fails, the step checks against the copy on the machine and says it is not up to date. With no copy, it fails and names `cargo deny fetch`. The licence check needs no network.

## Commands outside the gate

| Command | What it does |
|---|---|
| `cargo xtask test` | The `test` and `doctest` steps alone. |
| `cargo xtask fuzz-check` | The `fuzz check` step alone. |
| `cargo xtask kani [-j N]` | Proves every harness ([Proofs](proofs.md)). It takes hours, so it is no step of `ci`. |
| `cargo xtask layout`, `cargo xtask sizes` | The reports of the two checks of the gate. With `--shrink`, they lower and drop the entries of the lists that no longer apply ([Code conventions](code-conventions.md), "Checks"). `cargo xtask layout --fix-order <file>` puts the items of a file in order. |
| `cargo xtask stats [--exact]` | The files, lines and tests of each crate ([Testing](testing.md), "Counts"). |
| `cargo xtask i18n report` | For each offered language, the rows its catalog lacks and the rows it has that the list has not. It never fails. |
| `cargo xtask site --web` | Makes and checks the two sites the website is: the pages and the web app ([`web-app.md`](web-app.md), "Build and check"). It needs trunk, `wasm-bindgen` and `wasm-opt`. |
| `cargo xtask deploy-check <BASE_URL> [<BASE_URL>]` | Asks each deployed site what it sends: status, `Cache-Control`, `Content-Encoding`, `ETag` and an answer of `304` ([`website.md`](website.md), "The check after a deploy"). |
| `cargo xtask web-dpr [DIR]` | Runs the built web app in a headless Chrome or Chromium at several device scale factors, and fails when the canvas is not its CSS size times the ratio ([`web-app.md`](web-app.md), "The canvas and the device pixel ratio"). Run it after a change to the web shell. |
| `cargo xtask mcp-server-json SHA256SUMS.txt [--out FILE]` | Makes the MCP Registry's entry of a published release from its checksums ([Releasing](releasing.md), "Publish the MCP server to the registry"). |

## Files a command writes

Some files are written by a command and committed. Never edit them by hand: change the input, run the command, and commit what it writes.

| Command | Writes | Run it after |
|---|---|---|
| `cargo xtask stencils` | the stencil files beside each built `diacraft`, the stencil index `crates/engine/stencil-index/`, the stencil list of [`stencils.md`](stencils.md), and the count lines of `README.md` and `ROADMAP.md` | a change of a stencil's tables or of anything a master draws; `cargo xtask version set`, which runs it; a merge conflict in the index |
| `cargo xtask previews` | the pictures of the templates (`crates/ui-egui/previews/`) and their table | a change of a recipe in `crates/engine/src/template/previews.txt` |
| `cargo xtask licenses` | `THIRD-PARTY-LICENSES.txt` and `THIRD-PARTY-LICENSES-WEB.txt` | a change of `Cargo.lock` |
| `cargo xtask icons` | the icon data of `crates/engine/src/stencil/icon_data/` | a change of an icon list in `assets/icons/` |
| `cargo xtask langdata` | the language tables of `crates/doc/src/lang/` | a change of a pinned source (below) |
| `cargo xtask i18n extract` | `i18n/app/source.tsv`; a line that may hold a word of the ribbon outside a lookup macro is listed in `i18n/app/lint-allow.txt` as `path :: whole line` | a change of a translated word of the window |
| `cargo xtask help --write` | the website's help pages and guides, and `help/published.txt` | a change of a help topic; run `cargo xtask site --write` after it |
| `cargo xtask site --write` | the website's generated links, metadata, comparison tables, `sitemap.xml` and `robots.txt` | a change of a page, of `docs/parity-matrix.toml` or of the checklist's scores |
| `cargo xtask commands --write` | the command tables of `docs/commands/` | a change of a command |
| `cargo xtask layers --write` | the crate table of [Architecture](architecture.md) | a crate added, or a change of a crate's `description` |
| `cargo xtask kani --list --write` | the harness table of [Proofs](proofs.md) | a harness added or removed |
| `cargo xtask version set X.Y.Z` | the version in the root `Cargo.toml` and in `Cargo.lock`, and the stencil files | a release |

**The stencil index.** The files are the same on every machine. Some of their numbers are written to the last digit, which each system's maths library rounds its own way. So a stencil's table or builder never calls `f64::sin` and its kin. It calls `same_sin` and its kin (`crates/engine/src/stencil/model/maths.rs`), the functions of the `libm` crate, and a master's formulas use the same ones (`crates/calc/src/maths.rs`). `integration-tests/apps/diacraft-stencil-gen/it/other_maths.rs` holds the rule. To resolve a merge conflict in the index, take either side, or leave the markers, and run `cargo xtask stencils`. [Architecture](architecture.md), "Built-in stencils", says what the index holds.

A build whose index is missing, stale or unreadable stops, and its error names the command. A build with the engine's feature `stencil-tables` warns instead and reads the tables, so the stencil generator (`apps/diacraft-stencil-gen`) can always be built. The packaging scripts read the stencil files beside the built programs ([`releasing.md`](releasing.md), "The stencil files").

**Template pictures.** `cargo xtask previews` refuses pictures that pass 600,000 bytes together. A recipe's author runs the built generator with `--only <ID>`, `--pages <DIR>` and `--sheet <FILE>`, which needs no build slot. Each picture needs its row in `ATTRIBUTION.md`. Commit the recipes, the pictures and the table together.

**Licence lists.** The crates come from `cargo tree -p diacraft -p diacraft-cli --target T -e normal,no-proc-macro` for each target, not from `cargo metadata`'s graph of the whole workspace. Cargo fetches the sources of the Windows and macOS crates the first time (`cargo fetch --target <triple>`). `--check` fails for a crate with no licence text, a licence outside `deny.toml`'s list, or a crate that builds C code `xtask/src/release/licenses/policy.rs` does not name. It also fails for an entry there whose crate no build holds. A copy made on another machine is the same bytes.

**Icons.** Each folder of `assets/icons/` holds a pinned list, `manifest.toml`, the set's licence and the listed files, unchanged. To take another icon:

1. Fetch it at the pinned commit and put it in `outline/`.
2. Add its row with its SHA-256, in one block after the rows there.
3. Run `cargo xtask icons`.
4. Add its row to `ATTRIBUTION.md`.

After a merge of two branches that both add rows, keep both blocks and run the command again. Never merge the generated data by hand. The command reads only the repository, checks every digest and parses every icon before it writes anything. [Architecture](architecture.md), "Icons", says what it reads.

**The language tables.** `crates/doc/src/lang/lcid.rs`, `names.rs`, `quotes.rs`, `scripts.rs` and `weekdays.rs` come from ICU4C's `locmap.cpp` and Unicode CLDR's JSON, at the releases pinned in `PINS` of `xtask/src/generators/langdata.rs`. Nothing is fetched at build or run time, and `cargo xtask langdata` is no step of `ci`. To regenerate them:

1. Read the new source's licence file. It must say Unicode-3.0.
2. Unpack CLDR's JSON archive (`cldr-<release>-json-full.zip` of the `unicode-org/cldr-json` release) into an empty folder. `unzip <zip> -d <dir> LICENSE cldr-core/package.json cldr-core/supplemental/likelySubtags.json cldr-core/supplemental/weekData.json 'cldr-localenames-full/main/en/*' 'cldr-misc-full/main/*/delimiters.json'` takes what the tool reads.
3. Put ICU's `icu4c/source/common/locmap.cpp` and `locmap.h` of the pinned tag, and the repository's `LICENSE`, into one folder.
4. Run `cargo xtask langdata --cldr <cldr dir> --icu <icu dir> --i18n-source <craft-libs>/crates/i18n/data/source.txt`. The same command with `--check` says whether the committed files match.

The CLDR release must be the one craft-i18n's data was made from: `--i18n-source` refuses another. The ignored test `regenerating_from_the_real_sources_gives_the_committed_bytes` (`integration-tests/xtask/it/generators/langdata/langdata.rs`) does the same with `LANGDATA_CLDR` and `LANGDATA_ICU` naming the folders.

**The version.** It lives in `[workspace.package]` of the root `Cargo.toml`, and every crate inherits it. The programs, the files they write and the macOS `Info.plist` read it from there. `packaging/package.sh` takes it from the tag, which the release workflow checks against it.

## Tests

`cargo xtask test` runs the workspace's tests under nextest, one process per test, then the doctests. [Testing](testing.md) says what the tests are and how to write one.

## Proofs

`cargo xtask kani` proves the Kani harnesses. The full gate runs it as a separate step from `ci`, with Kani 0.68.0. [Proofs](proofs.md) says how to write, run and read a harness.

## CI

`.github/workflows/ci.yml` runs the gate on every push to `main`, on every pull request, and by hand (`workflow_dispatch`). A newer push to a pull request's branch cancels its older run. A push to `main` always runs to the end.

The workflow runs the gate itself, in DiaCraft's own `gate` job. It uses no third-party action but checkout and the cargo cache, each pinned by commit.

- **The job.** One Linux job on `ubuntu-26.04`, 210 minutes at most, with `permissions: contents: read`. It builds without craft-fonts. Its steps:
  1. check out (the whole history);
  2. free the image's unused toolchains, in the background;
  3. install the apt packages of `PACKAGES`;
  4. install Rust `RUST_VERSION` with clippy, rustfmt and the `wasm32-unknown-unknown` target;
  5. install cargo-nextest and cargo-deny;
  6. restore the dependency cache;
  7. run `cargo xtask ci`;
  8. check that the gate left `Cargo.lock` as it was.
- **The environment.** `CARGO_TERM_COLOR=always`, `CARGO_INCREMENTAL=0`, `CARGO_NET_RETRY=10`, `RUST_BACKTRACE=1` and `CARGO_PROFILE_DEV_DEBUG=line-tables-only`. CI runs nextest with the `ci` profile of `.config/nextest.toml` (600 seconds a test, no fail-fast). Local gates keep the default profile.
- **The Rust version.** Bump `RUST_VERSION` with the release the developers run. Keep it the same in `ci.yml`, `release.yml` and `deploy-site.yml`. A `rust-toolchain.toml`, if the repository gets one, wins.
- **The cargo tools.** cargo-nextest 0.9.152 and cargo-deny 0.22.2 are downloaded over HTTPS from their releases, checked against the SHA-256 written in the step, and run once to check their version. A wrong checksum or version fails the step. To move a tool, change its version and its checksum together. No third-party install action is used.
- **Pins and the cache.** Every `uses:` names an action by its full commit SHA, with the version in a comment. The cache restores in every run. Only a push to `main` or a run by hand saves it, and never a failed job.
- **The Windows and macOS jobs.** The `windows` job (`windows-latest`) and the `macos` job (`macos-latest`) take 75 minutes at most, with no cache and no action but `actions/checkout`. Each builds `diacraft` and `diacraft-cli` in release with `--locked` and runs `packaging/smoke.sh` on them. Each then makes the download with `packaging/package.sh`. They run no tests: the gate does, on Linux.
  - Windows builds with `--target x86_64-pc-windows-msvc`, so that the flags of `.cargo/config.toml` reach the programs and not the build scripts. It installs WiX, makes the `.msi`, installs it, runs it and removes it (`packaging/windows/check-msi.sh`).
  - macOS builds for the machine's own CPU with `MACOSX_DEPLOYMENT_TARGET=11.0`, and attaches, checks and detaches the `.dmg`.
  - The ARM64 builds are left to the release workflow.
- **The release workflow.** `.github/workflows/release.yml` runs on a pushed `v*` tag and by hand. It builds every download, smoke tests it, makes and runs each installer, and uploads them with `SHA256SUMS.txt` to a draft release. A run by hand uploads nothing and keeps each package as an artifact for 7 days. Its scripts are in `packaging/`, and `integration-tests/xtask/it/ci/packaging*.rs` tests them. [Releasing](releasing.md) says how to cut a release.
- **CodeQL.** `.github/workflows/codeql.yml` runs GitHub's CodeQL as an advanced setup on every push to `main`, every pull request to it, every Monday and by hand. It has one job each for `rust`, `actions` and `javascript-typescript`, all with `build-mode: none`. Its token uploads results and reads the repository, and nothing more.
  - `.github/codeql/codeql-config.yml` skips the three test trees, files named `tests.rs` or `*_tests.rs`, every `fuzz` folder, `crates/testkit`, `crates/testkit-base` and `proptest-regressions`. The sources, `xtask/src`, the scripts and the workflows stay scanned.
  - An alert in test code that a path cannot skip is read, and dismissed as "used in tests" when it is.
  - The default setup (repository settings, Code security) must stay off: while it is on, GitHub refuses the results of an advanced setup.
  - `integration-tests/xtask/it/ci/codeql.rs` holds these rules.
- **Reviews of pull requests.** CodeRabbit reviews no pull request on its own: `.coderabbit.yaml` turns `auto_review` off. Maintainers review a change with the CodeRabbit command line (`coderabbit review --agent` on its diff), and check each finding against the code before anything is fixed.
  - The review is advice and never blocks a merge. Do not make the CodeRabbit check a required status of `main`.
  - Every path filter starts with `!`, so a filter only takes files out of a review.
  - The reviewer reads `AGENTS.md` and this page for the project's rules.
  - `integration-tests/xtask/it/ci/coderabbit.rs` holds the file to these rules. To check a change to the file, validate it against the JSON schema at `https://coderabbit.ai/integrations/schema.v2.json`.
  - A real finding is fixed in the source tree and published again, not on the public branch.
- **Not part of this.** A feature or a fix does not change CI ([`AGENTS.md`](../AGENTS.md)). The Kani run is not in the workflow ([Proofs](proofs.md)).

## Moving code

Move code and edit it in separate commits. Git then follows the move, and a reviewer reads each edit alone.

- A commit that moves files or blocks changes only what the move needs.
- Add the full hash of a commit that only moves, reorders or formats code to `.git-blame-ignore-revs`. Add it once the hash is final, in a later commit.
- Run `git config blame.ignoreRevsFile .git-blame-ignore-revs` once in your clone. GitHub's blame view reads the file by itself.
- `git blame -C -C <file>` follows lines that moved between files.
