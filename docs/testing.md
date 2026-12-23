# Testing DiaCraft

This page says how DiaCraft is tested: where the tests live, how they run, and the rules of the tests that need more than an assertion. These are the ignored tests, the fuzz targets, the hostile-file sweeps, the memory and cost tests, the tests of threads and the window's tests. [`development.md`](development.md) has the gate that runs them, [`proofs.md`](proofs.md) the Kani proofs, and [`code-conventions.md`](code-conventions.md), "Where code lives", where a test file goes.

## Counts

| What | Count | How it is counted |
|---|---|---|
| Tests | 36,224 | The tests that the `test` step of a whole gate run of 0.2.8 ran: `cargo nextest run --workspace --lib --bins --tests`. Ignored tests are not in it. |
| Ignored tests | 659 | The `ignore` attributes on tests (635) and the tests that the `timed_twin!` macro makes (24). |
| Fuzz targets | 58, in 24 crates | The `[[bin]]` entries of the fuzz manifests (`crates/*/fuzz/Cargo.toml`, `xtask/fuzz/Cargo.toml`). |
| Kani harnesses | see [`proofs.md`](proofs.md) | The generated table of that page. |

The front pages round the test count down ("more than 36,000"). The command `cargo xtask stats` counts the `#[test]` attributes and `proptest!` blocks of each crate's sources and of the test trees that mirror it, with no build. With `--exact`, it asks each test harness for its list instead.

## Where the tests live

A crate's unit tests, integration tests and Kani harnesses are in three trees at the root, each mirroring the source paths: `unit-tests/`, `integration-tests/` and `kani-tests/`. [`code-conventions.md`](code-conventions.md), "Where code lives", gives the declarations. Each crate has one integration binary, `it`, whose root is `integration-tests/<crate path>/it/main.rs`. `crates/testkit` holds what tests of several crates share: the package builder, the hostile-file machinery and the counted kinds of drawings. The gate's `layout --deny` step fails on a test or proof file away from its mirror path, or one that no module declares ([`code-conventions.md`](code-conventions.md), "Checks").

## How the tests run

The gate runs the tests with nextest, one process for each test. `.config/nextest.toml` sets the limits. Each term of a filter in that file must match a test of the tree: `cargo xtask layout --deny` fails on one that matches none, so a test that moves takes its filter with it. The check reads `|`, `&`, parentheses, `test(=name)`, `package(name)` and `test(/name/)` with `^`, `$`, both or neither, and fails on any other expression.

The limits:

- **Time.** A test that runs 30 seconds is reported as slow and is killed at 120 seconds. The `ci` profile gives every test 600 seconds and runs every test after a failure. A few slow tests have a limit of their own, with a comment that says why.
- **Memory.** A test that peaks at 500 MB or more of resident memory goes into the `memory-heavy` group, which runs two at a time. The peak counts the test's own process or the child that it starts, so a test that starts a child under `ulimit -v` goes in when the child peaks at 500 MB or more. An added test of that kind goes into the list, and its commit says what it holds.
- **Count, never time.** A test of a cost asserts a count of work, never a time: a time moves with the machine's load. A timing is an `#[ignore]`d twin beside the counted test.
- **Timed tests by hand.** Run an ignored timing alone, on a quiet machine, with `cargo test ... -- --ignored <name> --nocapture --test-threads=1`. nextest ends any test at 120 seconds.
- **Fixed seeds.** A generated test uses a fixed seed and states its case count in the test, so the gate runs the same cases every time. An environment variable of the test widens a run by hand.
- **One process.** `cargo test -p diacraft-engine --test it` runs every test of the binary in one process. A test therefore keeps its state to itself: an engine test makes its sessions with `Session::isolated()`.
- **macOS.** macOS cannot limit a process's address space and has no `/proc/self/status`. A test that runs a child under `ulimit -v`, or reads the process's growth from `/proc`, takes `#[cfg_attr(target_os = "macos", ignore = "…")]` and runs on Linux in the gate.

## Programs that tests run

A few tests start a program of the machine, to hold what DiaCraft alone cannot show: another reader of a PDF, a real shell, a real archive tool. A test whose program is missing prints `SKIPPED` and passes on a developer's machine. Where the `CI` environment variable is set, as in the hosted gate, it fails instead, so the gate cannot pass without holding what the test holds. A test asks through `diacraft_testkit_base::tool`, never with a check of its own. The `gate` job of `.github/workflows/ci.yml` installs the programs that its image lacks: `poppler-utils` and `fish`.

| Program | Where the tests find it | What the tests use it for |
|---|---|---|
| `pdfinfo`, `pdftoppm`, `pdftotext`, `pdffonts` | `poppler-utils` | Reading the PDF files that DiaCraft writes and prints |
| `fish` | `fish` | Loading the fish completions of the command line |
| `pwsh` | PowerShell | Loading the PowerShell completions of the command line |
| `zip`, `unzip` | `zip` and `unzip` | The packaging scripts |
| `curl` | `curl` | The checks of the live website |
| `python3` | Python 3 | The smoke test of the web build |
| `mkfifo` | coreutils | Opening a pipe as a file |

## Ignored tests

An ignored test is compiled with the others and runs only when a command asks for it. No step of the gate or of CI asks for one. Two kinds run in the gate all the same: the tests ignored on macOS alone, and the children that another test starts. The other kinds run only when a person starts them. For each release, a person runs the memory tests, the long tests and the tests of the Windows clipboard ("The tests a release runs", below). The test's `ignore` attribute gives its reason in words.

| Kind | Tests | When it runs | How to run one |
|---|---|---|---|
| Ignored on macOS alone | 63 | In every gate run on Linux | `cargo xtask ci`, on Linux |
| Child of another test | 83 | With its parent, in the gate too. The parent starts it in a process of its own, most often under `ulimit -v`, and names its scenario in the environment. | Run the parent: `cargo nextest run -p diacraft-vsdx -E 'test(/^read::cost::memory_price::/)'` |
| Timing or measurement | 261 | By hand, when a question of time or memory needs a figure. Those that hold a reader or a writer to a limit also run for each release. | `cargo test -p diacraft-mxfile --test it model::text_hostile::timed_text_and_data_twins -- --exact --ignored --nocapture --test-threads=1` |
| Long or large run | 27 | By hand, for each release and after a change to the code that the test sweeps. Some hold more than 1 GB, so run them alone. | `cargo test -p diacraft-calc --test it colour_exhaustive -- --ignored --test-threads=1` |
| Pictures for a person to look at | 131 | By hand, at no fixed time | `ABOUT_SHOTS=<folder> cargo nextest run -p diacraft-ui-egui --run-ignored only -E 'test(a_look_at_about)'` |
| Office files for another program to open | 64 | By hand, at no fixed time | `ACROSS_LO_DIR=<folder> cargo nextest run -p diacraft-engine --run-ignored only -E 'test(=io::across::across::lo_files)'` |
| Other files made on request | 18 | By hand, when the files are wanted: fuzz seeds, the art of `assets/stencils`, demo drawings, a pinned table | `NATIVE_SEED_DIR=<folder> cargo nextest run -p diacraft-native --run-ignored only -E 'test(write_fuzz_seeds)'` |
| Needs what the gate lacks | 4 | By hand. Two open the app's window on the screen, one needs the language packs, and one the CLDR and ICU data. | `cargo nextest run -p diacraft --run-ignored only -E 'test(the_window_draws_the_ribbon)'` |
| The Windows clipboard | 3 | By hand, on Windows, for each release | `cargo nextest run -p diacraft-clipboard --run-ignored only -E 'test(/^windows::/)'` |
| Known faults | 5 | By hand, while the fault that the reason names is worked on. Four fail until it is mended, and one aborts by design. | `cargo nextest run -p diacraft-odg --run-ignored only -E 'test(visit_styles)'` |

- **Pictures and office files have no fixed time.** A person makes them after a change to what they show, and looks at them. No step of a release makes or looks at them. The scripts that open the office files in LibreOffice are not in the repository.
- **The folder.** A test that writes files takes the folder from an environment variable, which its reason or its comment names. Make the folder first. With the variable not set, some of these tests fail, and others write nothing and pass.
- **The time limit.** nextest ends a test at 120 seconds, so run a timing and a long run with `cargo test`.
- **The list.** `cargo nextest list -p <package> --run-ignored only` names the ignored tests of a package.

### Two ignored tests of behaviour

Two ignored tests check what DiaCraft does, not a time or a size. They are of the set of the memory tests, below. Both passed on 2026-12-23 on a build host, one at a time, in the test profile. Each takes more than 20 seconds, so each stays ignored.

| Test | Why it is ignored | Command | Time and peak resident memory |
|---|---|---|---|
| `every_seed_is_edited_in_the_room_the_target_leaves` | It holds the memory of the process down, as the fuzz target does. | `cargo test -p diacraft-engine --test it solutions::garden_panel_fuzzed::every_seed_is_edited_in_the_room_the_target_leaves -- --exact --ignored --nocapture --test-threads=1` | 58 s, 0.3 GB |
| `a_crop_drawing_past_the_outline_room_says_which_outlines_are_rectangles` | It takes minutes and more than 1 GB. | `cargo test -p diacraft-engine --test it solutions::garden_panel_files::a_crop_drawing_past_the_outline_room_says_which_outlines_are_rectangles -- --exact --ignored --nocapture --test-threads=1` | 266 s, 1.2 GB |

### The tests a release runs

A person runs three sets on the release commit ([`releasing.md`](releasing.md), "Make the release commit"). The gate does not show that a test of these sets fails. Read each summary: it names no failure, and as many tests as for the last release. A renamed test drops out of its set in silence.

**The memory tests** run on Linux, with nothing else running: some also hold a time to that of a plain case. Build them first: a compiler has no room under `ulimit`. Each command names the same six packages, so only the first one builds.

```
mem() { cargo nextest run --profile ci -p diacraft-odg -p diacraft-container -p diacraft-doc -p diacraft-vsdx -p diacraft-mxfile -p diacraft-engine --run-ignored only --test-threads 1 "$@"; }
mem --no-run
(ulimit -v 3000000; mem -E 'package(diacraft-odg) & (test(/^read::read_hostile::memory_/) | test(a_save_of_a_23_mb_part) | test(the_reviews_recipe_at_its_own_size))')
mem -E 'test(/stays_under_2_gib$/) | test(two_hundred_levels_deep_measured) | test(/is_charged_more_than_it_holds_in_memory$/) | test(the_densest_crop_save) | test(every_seed_is_edited_in_the_room) | test(a_crop_drawing_past_the_outline_room) | test(measure_the_save_of_250)'
mem -E 'package(diacraft-container) & test(/canon_scale::/)'
mem -E 'package(diacraft-mxfile) & (test(timed_a_million_cells) | test(timed_a_page) | test(timed_layers_that_share) | test(timed_cells_a_chain) | test(timed_cells_two_million))'
```

**The long tests** run with `cargo test`, which has no time limit. The other tests of that kind run with the memory tests, except `reproduce` and `a_shrinking_run`: these two are for a failure at hand.

```
cargo test --no-fail-fast -p diacraft-calc -p diacraft-route -p diacraft-help -p diacraft-engine --test it -- --ignored --test-threads=1 colour_exhaustive colour_hex props::long_ many_list_markers the_whole_grid_of_edits a_dry_run_before_each_save the_old_four_hundred_chains a_long_sweep_of
```

**The tests of the Windows clipboard** run on a Windows machine that nobody is using, with the command of the table. They replace what the clipboard holds.

## Fuzz targets

The fuzz crates are workspaces of their own: cargo-fuzz wants nightly and sanitizer flags. The gate's `fuzz check` step, also `cargo xtask fuzz-check`, type-checks every one of them, so a target that stops compiling fails the gate.

- **What it checks.** It finds every `Cargo.toml` outside the workspace that is in a folder named `fuzz`, is marked `cargo-fuzz = true` or depends on `libfuzzer-sys`. On each, one after another, it runs `cargo check --all-targets --all-features --keep-going` on stable into `<target dir>/fuzz-check`. It adds `--cfg fuzzing` through `CARGO_ENCODED_RUSTFLAGS`, so code under `#[cfg(fuzzing)]` is checked too. It also runs `cargo fmt --check --manifest-path <crate>/fuzz/Cargo.toml` for each crate and fails, naming the crate, when one is not laid out.
- **What fails it.** A target that does not compile, named with its crate. A `.rs` file in `fuzz_targets/` that is no `[[bin]]` of the manifest. A fuzz crate with no target. Any other `Cargo.toml` that is not the root's, a workspace member or part of a fuzz crate's workspace. The repository has no `vendor/` folder; one would need an exemption in that rule.
- **What it does not check.** That a target runs, finds anything or links with the sanitizer. A target that needs a nightly feature fails here, on stable. Warnings are not errors. Clippy does not run on the fuzz crates, so the lints of the workspace do not reach them.
- **No C++.** `libfuzzer-sys` compiles LLVM's libFuzzer unless `CUSTOM_LIBFUZZER_PATH` names a library. A check links nothing, so the step names an empty `libfuzzer-stub.a` in its folder and needs no C++ compiler.
- **Lock and network.** A fuzz crate's `Cargo.lock` is git-ignored. The step makes it from the workspace's lock whenever that changes, so the check sees the versions that ship. `cargo update --workspace` then adds `libfuzzer-sys` and `arbitrary`, offline first, and online only when that fails. When neither works, the error says "a network or lock problem".
- **Pins.** Every fuzz manifest pins `libfuzzer-sys` to `=0.4.13` and `arbitrary` to `=1.5.0`, and a test checks that they agree. To move them, change every fuzz manifest in one commit.
- **The full gate.** It runs each target that a change added or touched for ten minutes.

**How a target is run by hand.** Make the crate's `Cargo.lock` as the check does: copy the workspace's, then run `cargo update --workspace --offline`. Then build in the crate's folder, with a `CARGO_TARGET_DIR` of its own:

```sh
RUSTFLAGS="--cfg fuzzing -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares -Cdebug-assertions -Cno-vectorize-loops -Cno-vectorize-slp" cargo +nightly build --release --offline --target x86_64-unknown-linux-gnu --bin <target>
<target dir>/x86_64-unknown-linux-gnu/release/<target> <corpus dir> -max_total_time=600 -timeout=10 -rss_limit_mb=2048 -artifact_prefix=<artifact dir>/
```

Keep the corpus and the artifact folders outside the worktree. The check fails on an untracked folder that holds a `Cargo.toml`, and an artifact is a crash input that is never committed. A crash or a hang is a bug: minimise the artifact, build the input again in code in a regression test, and fix the cause. libFuzzer starts with inputs of 4 bytes and grows them slowly. A target whose input needs more than a few dozen bytes starts with `-max_len=4096 -len_control=0`.

### The targets

Each target's file says what its input is and what it holds, and most crates keep the law in their `fuzz` crate's `lib.rs`, which the crate's own tests run on crafted inputs. Every target holds the same floor: no panic, no hang, a refusal in words, and a result within the reader's caps.

| Crate | Targets | Input |
|---|---|---|
| `crates/bpmn/fuzz` | `bpmn_read` | Any bytes as a BPMN model, and models made of the elements of the language. |
| `crates/calc/fuzz` | `cell_reference`, `row_refs` | Any text as a cell reference, and the references to a section's rows in formula text. |
| `crates/clipboard/fuzz` | `web_format_map`, `x11_selection` | The browser's web custom format map, and what an X server and other programs send the clipboard. |
| `crates/container/fuzz` | `canon_compare` | The content check on two mutated copies of one package (below). |
| `crates/data/fuzz` | `wizard_table` | CSV, TSV and XLSX bytes, and input placed inside a workbook built in code. |
| `crates/doc/fuzz` | `lang_tag` | Any text as a language tag. |
| `crates/dot/fuzz` | `dot_read` | Any bytes as a DOT graph, and files made of the words of the language. |
| `crates/emf/fuzz` | `emf_write` | A recipe of the calls a page's walk makes on the EMF writer. |
| `crates/engine/fuzz` | `paste_data`, `paste_diagram`, `convert_metafile`, `graph_open`, `model_open`, `graphml_open`, `scene_write`, `mermaid_open`, `garden_panel_follow` | Another program's clipboard data and diagrams; a picture converted to a group; files opened as DOT, BPMN, GraphML and Mermaid; a drawing written as an Excalidraw scene and read back; the garden and panel rules after an edit. |
| `crates/graphml/fuzz` | `graphml_read` | Any bytes as a GraphML file, and files made of the elements of the format. |
| `crates/help/fuzz` | `help_markdown`, `help_catalog`, `help_query`, `help_tables` | A help topic, a catalog and a packed file, a search query, and the tips, map and sections tables. |
| `crates/mermaid/fuzz` | `mermaid_read` | Any bytes as a flowchart's text, and texts made of the words of the syntax. |
| `crates/mxfile/fuzz` | `mxfile_decode`, `mxfile_read`, `mxfile_embed`, `mxfile_style`, `mxfile_label`, `mxfile_page` | A draw.io file, its compressed pages, cells that collide on purpose, an image that holds a diagram, a style string, a label and a page of cells. |
| `crates/native/fuzz` | `native_read`, `native_package`, `clipboard_fragment`, `native_lazy` | A `.diacraft` file, a valid package with one entry replaced, the clipboard's shapes format, and the reader that reads a master only when asked. |
| `crates/odg/fuzz` | `odg_read`, `odg_write`, `odg_tier2`, `canon_compare` | A package or a flat drawing, a read and a write with edits, DiaCraft's own data in a drawing, and the content check of drawings. |
| `crates/prefs/fuzz` | `prefs_load` | The person's settings, a word list, a language tag and file names. |
| `crates/proof/fuzz` | `custom_dictionary`, `dictionary_pair`, `check_text`, `add_dictionary_archive` | A word list, an `.aff` and `.dic` pair, any text with spans of language, and an archive of dictionaries. |
| `crates/route/fuzz` | `route_scene` | Obstacles, wires, settings and a request, routed within a work budget. |
| `crates/scenejson/fuzz` | `scenejson_read`, `scenejson_relationships` | Any JSON and mutations of a valid scene, and generated groups, frames, bindings and labels. |
| `crates/sheetxml/fuzz` | `sheetxml_read`, `model_decode` | The sheet codec and the whole-model decoder on any part. |
| `crates/svg/fuzz` | `svg_read` | An SVG document, the body of one, or elements that collide on purpose. |
| `crates/vdx/fuzz` | `legacy_xml` | Any bytes, and any markup inside a shape, through the legacy XML drawing reader. |
| `crates/vsdx/fuzz` | `vsdx_read`, `vsdx_carry`, `vsdx_roundtrip`, `vsdx_shape_data_sets`, `vsdx_rowset` | The package reader, the carrier of DiaCraft's data, a read and an unedited save, the shape data sets part, and a data set's rows (below). |
| `xtask/fuzz` | `icon_svg`, `icon_filled` | Any bytes as one icon file for the icon importer, plain and filled. |

**The VSDX targets.** They share the crate's library: the seeds (`seeds.rs`), the recipes that turn bytes into a package (`inputs.rs`, `plan.rs`) and the properties (`checks.rs`). No corpus file is used or committed. Every seed is built in code, and a target replaces or splices into one part and packs the archive again with right checksums, so the change reaches the reader past the container.

- `vsdx_read` gives a document or a refusal. A document passes the model's caps, its held parts are the package's bytes exactly, and a second read gives the same document.
- `vsdx_carry` plants parts in and out of `/diacraft/` and edits the relationships and items of DiaCraft's part. Nothing outside `/diacraft/` is taken as a blob, no macro part reaches a type that allows none, and the judge stays under `max_carry_steps`.
- `vsdx_roundtrip` reads, saves unedited into the file and reads again. The second read equals the first, and the save writes no part but `docProps/app.xml`. It never writes a part the first read refused.
- `vsdx_shape_data_sets` and `vsdx_rowset` read one part each. A document that read saves with the part's bytes kept, and a rowset holds no more columns and rows than a data set holds.

**The content check's targets.** `canon_compare` of `crates/container/fuzz` compares two mutated copies of a package under every rule of the content check. `canon_compare` of `crates/odg/fuzz` compares drawings built from the fuzzer's choices and the fuzzer's own bytes. The container's law is in its `crates/container/fuzz/src/lib.rs`, which `integration-tests/crates/container/it/canon/canon_fuzz.rs` runs on 3,000 generated packages in every test run.

- **The count is symmetric where nothing orients it.** Two rules orient the check: `Rules::ignored_when_extra` (DiaCraft's own markup in an `.odg` counts as nothing when only the second file has it) and `Rules::twinned` (an `xml:id` beside an equal `draw:id`). Elsewhere a target asks `count(a, b) == count(b, a)`.
- **The orientation holds where it is planted.** An attribute or element of the oriented namespace is no difference when only the second package has it, and one when only the first does.
- **Names.** The container's target plants `xmlns=""` where a rule reads a name. A part that breaks XML Namespaces 1.0 is compared as bytes.

## Hostile-file sweeps

A clean fuzz run and costs measured on one fixture have both missed hangs that timed, crafted inputs found. The sweeps put such inputs in every test run. Each format gets deterministic hostile files, and each case runs on its own thread with a wall-clock budget. A mutant the reader lets in goes on through the rest of the program. The fuzz targets look at random for hours; the sweeps look at the same places in seconds, and past the reader.

- **Where.** `crates/testkit/src/door/` is the machinery: seeds, ZIP and XML writers, mutations, the pipeline, the run and the random numbers. Each format's test builds a `Door` and calls `sweep`: `integration-tests/crates/vsdx/it/read/reader/door.rs`, `integration-tests/crates/odg/it/read/door.rs` (packaged and flat), `integration-tests/crates/native/it/door.rs` and `integration-tests/crates/mxfile/it/read/door.rs`.
- **Seeds.** A few for each format, made in code, the same bytes on every build. Each seed goes through the whole pipeline unmutated, twice, before any mutant is made. A seed that fails or does not end fails the sweep.
- **Mutations.** Nineteen classes in four groups, from a fixed stream of random numbers, each class about as often as the others:
  - bytes: flips, overwrites, cuts and copies, on the file or inside one entry written again with true checksums;
  - entries: written twice, taken out, moved, renamed to a hostile name, or replaced by a run of one byte;
  - a ZIP writer that lies in one field of a header, a central record or the end record;
  - XML: deep nesting, floods of attributes, entity ladders, numbers past every range, deep and circular formulas, loops of references and long chains of linked items.
- **What a case goes through.** On a 2 MiB thread, in the engine's files in memory (`diacraft_engine::memfs`), the engine opens the mutant with `file.open`. A mutant let in is drawn as a PNG, has its first shape moved and is saved three times, and each file written is opened again.
- **Failure.** A step refused in words is no failure. A case fails on a panic or on `EngineError::Internal`, which an export that met a bug is. It also fails on a `Recovered` or `ShapeFailed` skip of the export and on a refusal with no words. So does a written file that the engine will not open again or opens with other pages.
- **The budget.** A case has 20 seconds, and 200 times what the slowest seed takes on the machine for each 64 KiB of the mutant, at most 80 seconds. A case past its budget ends the sweep. Each sweep also checks each reader's counted budgets on every mutant before the engine's open.
- **The door count.** A sweep fails when too few mutants pass the reader. `assert_door(25, n)` asks for a quarter of the cases and `n` classes, and `assert_classes` asks that every class that fits a seed made a mutant.
- **Parts.** The draw.io and `.odg` sweeps are cut into parts that nextest runs side by side, together making each case once. `assert_every_class_is_made` makes every case's mutant, runs none, and fails when a class that fits a seed is never made.
- **Limits.** The sweeps have a slow-timeout of 600 seconds in `.config/nextest.toml`. None peaks over 500 MB, so none is in the `memory-heavy` group.

| Variable | Effect |
|---|---|
| `DIACRAFT_DOOR_CASES=n` | n cases for each format (300 by default). A long search runs with `cargo test -p <crate> --test it door:: -- --nocapture --test-threads=1`. |
| `DIACRAFT_DOOR_SEED=n` | Another stream of random numbers. |
| `DIACRAFT_DOOR_BIG=1` | Adds the heavy sizes: nests of 100,000 levels, bombs of 16 MiB. It takes minutes and up to 2.7 GB. |
| `DIACRAFT_DOOR_CASE=i` | Runs case `i` alone, dumped whatever happens, its refused steps in full. |
| `DIACRAFT_DOOR_BUDGET=secs` | Gives each case that many seconds, to run a supposed hang to its end. |
| `DIACRAFT_DOOR_DUMP=name` | Writes each distinct failure, a note and the seeds to `$TMPDIR/diacraft-door/name`. It refuses a `TMPDIR` under `/tmp`. |

A failure names its case, its seed and the line that replays it, such as `DIACRAFT_DOOR_CASE=192 DIACRAFT_DOOR_SEED=11 DIACRAFT_DOOR_DUMP=1`. Each finding's regression test is in the run and holds its vector. [`gaps.md`](gaps.md) lists what the sweeps leave open.

## Tests of the memory a read may use

The engine counts what a read must leave room for in one ledger for each budget (`diacraft_engine::memory::Budget`). The running program has one budget, the process's, and every session made with `Session::new()` is on it. A session makes its budget the thread's current one while a command runs, so the free functions of `memory` charge the session that runs them.

- **A test's sessions.** A test makes its sessions with `Session::isolated()` (the `test-support` feature), on a budget no other test charges. A second session beside the first is `Session::with_budget(first.budget().clone())`, and memory held beside a session is `session.budget().hold(n)`.
- **The process's ledger.** A test that asserts a figure of the process's ledger, or reads tens of thousands of shapes, runs its case in a child process of the same binary. It uses `ulimit -v 3000000` where a case must not abort. `integration-tests/crates/engine/it/io/disk/vsdx_memory.rs` is the pattern.
- **Threads under an address limit.** A child that reads two large files one after the other on two threads sets `MALLOC_ARENA_MAX=1`. The test programs run on the system's allocator, and glibc keeps the address space of a drawing that is gone for the thread that read it. The apps run on mimalloc, which gives that memory to any thread.
- **Waits.** A read waits up to 30 seconds for a running read (`memory::read_wait`). A test that holds a reservation in the thread that then reads sets no wait (`memory::set_read_wait`).
- **Turns.** A thread that reads a file for another thread keeps a `memory::Turn` until the drawing is handed over or dropped. What the thread holds counts as part of its read for that long, so a waiting read never takes a budget that still pays for it.
- **Refusals.** A test of a refusal asserts the words and the kind of trouble (`out_of_memory`, `too_big`), not only that the read was refused.

### The counted law

Four test binaries count every allocation (`stats_alloc`, passing each call to the system's allocator), and read in a child a file of each kind of thing a drawing repeats:

| Test | Reader |
|---|---|
| `integration-tests/crates/sheetxml/it/model/vocab/model_memory.rs` | The whole-model codec |
| `integration-tests/crates/vsdx/it/read/cost/memory_counted.rs` | The VSDX reader |
| `integration-tests/crates/odg/it/read/memory_counted.rs` | The `.odg` reader |
| `integration-tests/crates/mxfile/it/model/memory_counted.rs` | The draw.io reader |

- **The law.** A charge covers the bytes the model keeps, an eighth of them for the allocator's size classes, and 24 bytes for each allocation. A kind is read at a count one more than a power of two, where a vector grown by doubling holds the most room.
- **Text.** Every name, value, formula, run and kept string is charged at nine eighths of its length, rounded up. Each test holds a formula of 10 KiB, a run of 64 KiB and a kept text of 1 MiB to the law.
- **The engine's own count.** The charge of each kind is also at least the engine's count of the model, `held_bytes_of`, which the ledger and the edits use. A reader's charge is never under that count.
- **The draw.io reader** is held from both sides: never under the law, and never more than 1.15 times over it.
- **The finish.** A draw.io read is followed by a finish that holds the evaluator's memo beside the model. `diacraft_calc::commit_scratch_estimate` finds that memo from the page's formulas before any is worked out. `finish_reserved` refuses a drawing at once when the model and the largest page do not fit. The page of a DOT, GraphML, BPMN or Mermaid file is worked out in parts of 64 MiB of memo, so it asks for one part and not for the page.
- **The estimate is never over the need.** A `drawiofile` test reads each kind at 1, 8 and 33 units and holds the estimate under what the finish holds. A drawing it refuses is one the finish would have refused.
- **Resident size.** The growth of a child's resident size is checked only within twice the charge. It misses untouched room, holds the decode's transients and moves with the platform's allocator, so a test against resident size alone measures the platform.
- **mimalloc.** The app and the command line run on mimalloc, whose size classes the eighth covers. A count under mimalloc is a scratch build by hand: a counting wrapper of it needs `unsafe`, which no crate of the project has.

`integration-tests/crates/vsdx/it/read/cost/memory_price.rs` holds whole VSDX reads to the growth of the process.

## Tests of what an edit costs

An edit costs what it touched, and the tests say so by a count of work.

- **What `calc` was asked.** `diacraft_calc::work::formulas_asked()` counts the formulas the dependency walk asked. `integration-tests/crates/engine/it/draw/shapes/edit_index.rs` holds that on a page of 1,500 shapes each edit asks only the formulas of the shapes it replaced. The index is `crates/calc/src/propagate/index.rs`, owned by the engine's session.
- **Across pages.** `integration-tests/crates/engine/it/sheetview/sheet_hostile.rs`, `integration-tests/crates/engine/it/draw/page/page_readers.rs`, `.../draw/page/unpaged_readers.rs` and `.../draw/shapes/reached_pages.rs` count what reaches other pages, the document's sheet, styles and masters. `integration-tests/crates/calc/it/propagate/inherited_values.rs` counts a style's cell changed on 64 pages.
- **The old walk is the oracle.** `unit-tests/crates/calc/src/propagate/affected/oracle.rs` is the walk of every formula that each edit made before the index. A property test of 1,000 generated pages and up to 13 generated edits holds the index to that walk at every step. The case count is in the test.
- **The timed test.** `integration-tests/crates/engine/it/io/formats/nativefile/native_speed.rs` holds an edit after a `.diacraft` open to 1.25 times one after a `.vsdx` open. Run it alone: `cargo test -p diacraft-engine --test it -- --ignored an_edit_after_a_diacraft_open --nocapture --test-threads=1`.

**Many shapes and many files.** A test that needs thousands of shapes makes them in one edit, not one `shape.drop` at a time: each drop is a command with a step of history. `integration-tests/crates/engine/it/draw/shapes/drop_page_scan.rs` counts what a drop reads. The sweeps of chains of saves, `resave_sweep.rs` and `save_check_before.rs`, run fixed seeds and assert what the chains cover (`assert_covers`), not a time. The time of a test of many saves is the disk's: keep the gate's `TMPDIR` on a disk that other builds are not writing to.

**The routing scene.** `Scene::reads()` counts what the kept routing scene read: pointers walked, shapes, `Connect` rows, route rows and whole pages. A move costs one shape and one walk of the pointers, a connector's own cell costs that connector, and a change of the page, a style or a master costs every shape. The tests are in `unit-tests/crates/engine/src/draw/route/route_scene/`, each in the folder of the source file it tests:

- `a_scene_put_right_equals_a_fresh_one` runs 300 sequences of up to 40 edits from a fixed seed. It holds the scene put right to a fresh scene and to an oracle with readers of its own. `ROUTE_SCENE_SEED` and `ROUTE_SCENE_CASES` widen a run by hand, and then the counts are not held.
- A panic the guard caught (`Session::panics_caught`) fails a case, as it does in `integration-tests/crates/engine/it/draw/shapes/edit_random.rs`.
- The prices of the charge are pinned by count (`each_price_is_pinned_and_they_add_up`), a scene at the caps is built in a child under `ulimit -v 3000000`, and the timings are ignored tests in `unit-tests/crates/engine/src/draw/route/route_scene/scene/timed.rs`.

**The pointer's scene.** The window's scene of a page is made again after every change from the scene it held (`Scene::build_after`). A top-level shape still held as the same `Arc` is copied, not read. `integration-tests/crates/ui-egui/it/edit/scene/scene_reuse.rs` counts the rows, sections and list reads of each build on a page of 400 crops. It holds each scene, after eleven kinds of change, to a scene made from nothing.

### What each command costs

Each test below builds a crafted page and holds a count of work. The times some print are not asserted, as they move with the
load of the machine. The yardstick is the recalculation of the whole page.

| Area | Test | What it holds |
|---|---|---|
| A move | `integration-tests/crates/engine/it/draw/shapes/edit_cost.rs` | One `shape.move` on a page of 500 shapes and 300 connectors works out what it changed and what reads it, a small share of the page. The cost is mostly listing the formulas that read other shapes. |
| Connectors routed again | `unit-tests/crates/engine/src/draw/route_cost.rs` | On pages of 10,000 connectors that share one route section, a move routes them in the edit's own two walks. A shape's 10,000 connection points are read once, and each route's rows once for the jumps. |
| Arrange | `integration-tests/crates/engine/it/draw/place/arrange.rs` | Turning, flipping, aligning and resizing work out the shapes they move. Reordering works out nothing, as the order is a list. |
| Format | `integration-tests/crates/engine/it/formatting/format_cost.rs` and `format_scale.rs` | A format writes a few cells, and a text of many runs costs in proportion to its runs. A split takes out the rows it leaves behind in one pass, which the unit tests count. `shape.formatting` over a range reads rows that agree once each. |
| Clipboard, group and ungroup | `edit_cost.rs` and `clipboard_limits.rs` | The page is walked once for all the ids named. The connectors glued to a shape that goes are found in one walk, but a cut or a delete looks each connector it routes up from the top of the page. |
| Connector commands | `integration-tests/crates/engine/it/draw/connect/connectors/connect_cost.rs` | The commits and steps of `connector.autoconnect`, `style`, `reset`, `edit_path` and `line_jumps`, against the page's. The jump pass gives up past 4,000,000 pairs of legs and rewrites nothing. |
| Stencil files | `integration-tests/crates/engine/it/stencil/store/stencil_hostile.rs`, `stencil_kept_text.rs` and `stencil_line_pins.rs` | Work is charged to what a file holds: 3,000,000 shapes, rows, cells and styles for a copy. The style search compares each style once. `stencil_hostile.rs` holds each case to 60 s, which asks whether it hangs. |
| Page setup and Auto Size | `integration-tests/crates/engine/it/draw/page/page_setup_cost.rs` | Auto Size makes one walk of the page. A growth on the left or the bottom carries every top-level shape once. |
| Templates | `integration-tests/crates/engine/it/template/template.rs` | `file.new {template}` costs the same commits on an empty session as on the full page it replaces. |
| Shapes a command names | `unit-tests/crates/engine/src/draw/loops_cost.rs` | Each command walks the page one to five times, whatever the number of shapes it names. |
| A drop | `integration-tests/crates/engine/it/draw/shapes/drop_page_scan.rs` | A repeated drop reads under 1,000 list elements on pages of 2,000 and 20,000 shapes. It walks the page when a shape may be a container, when cells it wrote are worked out, when it snaps, and for an organization chart's position. |

## Tests of threads

`DIACRAFT_THREADS=n` sets how many threads a run of the app, the CLI or a test draws, saves and opens on. 1 is the single-threaded path, which makes no thread; unset, it is the cores less one, between 1 and 64. A test sets it for a child process, because a test cannot set its own process's environment. [`architecture.md`](architecture.md), "Threads", has the design.

- **The same result at any count.** Each test runs at 1, 2, 7 and 31 threads and compares the results whole. The renderer: `integration-tests/crates/render/it/frames/par/par.rs`, with `Parallel::eager` so a small page is shared out. The save: `integration-tests/crates/engine/it/threads/par_save.rs` and `par_write.rs` in the container, VSDX and native trees. The open: `par_read.rs` in the container, OPC, VSDX, `.odg` and native trees, and `integration-tests/crates/engine/it/threads/par_open.rs`.
- **The threads ran.** `Renderer::par_stats` says a frame was drawn on threads. Without it, a test that drew on one thread would pass for ever.
- **One rule.** `the_frame_the_save_and_the_open_read_diacraft_threads_alike` reads the three counts in a child for each of twelve settings. In children under `ulimit -v` of 3 and 16 GB, a frame and a save take the threads that `diacraft_container::spare::threads_fit` gives.
- **Memory.** The threads hold no more between them than one thread does. `integration-tests/crates/render/it/painting/effects/memory.rs` draws on 31 threads in a child (`RENDER_MEMORY_THREADS=31`). The save tests under `ulimit -v 3000000` pass at `DIACRAFT_THREADS=31`. The VSDX `par_read.rs` counts every time the trees in flight pass the budget set aside for them, and holds that count at none.
- **Panics.** A worker that panics is an error in words: the container's `par` and `zip/write` tests and the VSDX `write/par` tests make one. A read's thread is made to panic by a test-only mark in a part (`work.rs`, `test-support`).
- **Starts.** The container's lane tests count worker starts exactly, with no sleep and no retry: it starts no more workers than the tasks in flight need, under any schedule.
- **The picture of a saved file.** An `.odg` or `.diacraft` save's preview is held to a budget of work charged before the work, not to a time. A save made with `Clock::stepping`, for which every deadline has passed, writes the same bytes. `integration-tests/crates/render/it/output/export/preview.rs` counts the work.

The timings are ignored tests, run alone in a release build, one process for each thread count. Read the machine's load beside each figure.

| Test | Run |
|---|---|
| Renderer | `BENCH_THREADS=1,4,16,31 cargo test -p diacraft-render --release --test it par_bench -- --ignored --nocapture` |
| Save | `PAR_FORMAT=diacraft PAR_SHAPES=12000 DIACRAFT_THREADS=4 cargo test --release -p diacraft-engine --test it -- --ignored par_save_times --nocapture --test-threads=1` |
| Open | `PAR_FORMAT=vsdx PAR_SHAPES=12000 PAR_PAGES=40 DIACRAFT_THREADS=4 cargo test --release -p diacraft-engine --test it -- --ignored par_open_times --nocapture --test-threads=1` |
| Preview | `cargo test -p diacraft-engine --lib odgfile::preview_cost -- --ignored --nocapture --test-threads=1` |

`PAR_FORMAT` takes `vsdx`, `diacraft`, `odg` or `pictures`. `PAR_FRESH=1` opens the drawing again before each save. `PAR_KEEP` keeps the generated files for a profile, and `par_open_stages` times each stage of an open. Profile in user space, as `perf record -e cycles:u`.

## The window's tests

The window's tests (`integration-tests/crates/ui-egui/it`) must give the same answer on a quick machine and a busy one.

- **The window's clock.** The window reads its own `Clock` for every timer, never the machine's. Every test window's clock stands still until the test advances it (`window.advance(duration)`). `DIACRAFT_TEST_CLOCK=real` or `tick:N` shows which tests depend on a timer; CI does not set it. `integration-tests/crates/ui-egui/it/window/clock/clock.rs` scans the sources so that nothing else reads the time.
- **The window's threads.** A dialog, a file being read, a picture and the font scan each answer when the machine lets them. `Rest::rest` draws a frame, waits while a thread has an answer to give, and runs the window to rest. Never call `Harness::run` on a window. A test that holds a thread on purpose uses `rest_holding`.
- **Load.** To see a test under a slow machine, prefer the clock hook to a busy-loop load. Started by hand, keep the loops in an array, give each one `timeout`, and run no more than eight.

**Characters no face draws.** `egui_kittest` builds every test window with `MissingGlyphPolicy::Panic`, so a label of ours with a character no face draws fails a test. The shipped window keeps egui's default, a box, and never panics. In a test window the panic is caught, counted (`ui_panics`) and shown in the status bar.

- **A person's text is laid out as shipped.** A test that types, pastes or reads a person's text uses `support::as_shipped(&window)` or builds its window with `support::shipped_window(app, size)`.
- **The hostile texts.** `integration-tests/crates/ui-egui/it/window/fonts/glyphs.rs` types each of `hostile()` into every kind of box and shows it in every panel. `integration-tests/apps/diacraft-web/it/glyphs.rs` does the same for the web shell's window, with no browser.
- **A word of ours stays strict.** A label of ours with a character the faces lack fails a test. The proportional chain is Ubuntu Light, then Hack for arrows and box-drawing characters.

## The command line's tests

`integration-tests/apps/diacraft-cli/it/term/ux.rs` tests the colours of the help and messages, the shell completions and the manual pages. No colour reaches JSON, the MCP stream or an exit status.

- The colours and the width at a terminal are tested in a pseudo-terminal that `integration-tests/apps/diacraft-cli/it/term/pty.rs` makes with `rustix`, on Unix only. A Windows run has the rules' unit tests in `unit-tests/apps/diacraft-cli/src/term/tests.rs`.
- The shells test the completion scripts: bash must be installed, and zsh, fish and PowerShell are used where present. The bash driver asks the registered function what it completes, so a change in the generated function names after a `clap_complete` upgrade fails it.
- Every test removes `NO_COLOR`, `CLICOLOR`, `CLICOLOR_FORCE`, `TERM` and `COLUMNS` from the program's environment first.

## The language packs

`integration-tests/crates/proof/it/shipped.rs` reads the packs of a desktop package as a program does:

```sh
DIACRAFT_LANGUAGE_PACKS_DIR=<folder> cargo nextest run -p diacraft-proof --run-ignored all -E 'test(every_pack_of_the_table)'
```

[`development.md`](development.md), "Build and run", says how to lay the packs out.

## The synthetic stencil catalogue

`diacraft_engine::stencil::synthetic`, compiled only with the `test-support` feature, appends 24 families of 253 masters to the shipped stencils for the thread that holds `synthetic::install()`. Make a `Session` after installing it.

- Four families open in a session, and the late match "Zephyr Needle" is last in the last closed one. A hidden master and two masters of one name are among them.
- Every fourth master is made by code with 192 rows, as the heavy ones of a real stencil are.
- `synthetic::NESTED` puts three closed families in folders inside a category, so the tests drive nested folders.
- `diacraft_engine::stencil::work` counts the descriptors read, the lookups, the list entries, the geometry built and the masters made, so a test holds a cost to a count.

The timing twins are `cargo nextest run -p diacraft-engine --run-ignored only --no-capture -E 'test(timed_the_catalogue)'` and the same with `-p diacraft-ui-egui -E 'test(timed_the_window)'`.
