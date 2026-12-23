# Proofs

DiaCraft proves parts of its code with [Kani](https://model-checking.github.io/kani/) 0.68.0, with CBMC 6.11, a bounded model checker for Rust. A **harness** is a function marked `#[kani::proof]`. It draws its inputs with `kani::any()` and asserts a property, and Kani either proves the property for every input of those types or gives a counterexample. A unit test names a few inputs. A harness covers NaN, the infinities, zero and the ends of a range without naming them.

The table lists the crates with Kani harnesses and the `#[kani::proof]` attributes in each. A macro that writes one attribute makes a harness for each use, so Kani may list more. `cargo xtask kani --list --write` writes the table, and `cargo xtask docs` fails when it is out of date. The front pages round its total down.

<!-- generated: proofs -->
| Crate | Harnesses |
| --- | ---: |
| apps/diacraft-cli | 1 |
| apps/diacraft-web | 1 |
| crates/bpmn | 3 |
| crates/calc | 55 |
| crates/color | 5 |
| crates/container | 28 |
| crates/data | 9 |
| crates/doc | 32 |
| crates/dot | 8 |
| crates/emf | 25 |
| crates/engine | 226 |
| crates/fonts | 4 |
| crates/formula | 2 |
| crates/geom | 43 |
| crates/graphml | 1 |
| crates/help | 1 |
| crates/layout | 4 |
| crates/mermaid | 8 |
| crates/metafile | 44 |
| crates/mxfile | 37 |
| crates/native | 8 |
| crates/odg | 70 |
| crates/pdf | 10 |
| crates/pptx | 6 |
| crates/render | 43 |
| crates/route | 24 |
| crates/scenejson | 29 |
| crates/sheetxml | 25 |
| crates/svg | 1 |
| crates/text | 2 |
| crates/ui-egui | 69 |
| crates/units | 6 |
| crates/vdx | 7 |
| crates/vsdx | 10 |
| xtask | 4 |
| **Total** | **851** |
<!-- end generated -->

## Where harnesses live

- **The file.** A module's harnesses are in `kani-tests/<source path without .rs>/kani_proofs.rs`. The source file declares it as `#[cfg(kani)] #[path = "…"] mod kani_proofs;`. [`code-conventions.md`](code-conventions.md), "Where code lives", gives the paths.
- **One declaration.** Exactly one source file declares each harness file, once, under `#[cfg(kani)]`. Nothing else compiles it, so `cargo xtask kani` and the `kani check` step fail on a harness file that no source declares.
- **The crates.** `cargo xtask kani` finds the crates with harnesses by these declarations. It fails a crate in which Kani verifies no harness, so add the declaration with the crate's first harness.
- **Binaries.** `cargo kani` proves the harnesses of a binary target as it does a library's. A crate that is only a binary, or whose proved code is the binary's, as `xtask`, declares them in modules of the binary (its `main.rs` and the modules under it).
- **Ordinary builds.** `cfg(kani)` is off in every ordinary build, so no `cargo build`, `clippy` or `test` compiles a harness. The workspace lint table lists the cfg (`unexpected_cfgs`), and `cargo xtask brands` and `stats` do not count a harness file as shipped code.

## Run them

`cargo xtask kani` proves every harness of every crate with harnesses, one crate after another, `-j N` harnesses at a time. N is 4 unless given: each harness is a CBMC process, and the machine is shared. Each harness has a limit of 1,500 seconds (`HARNESS_TIMEOUT` in `xtask/src/code/kani.rs`). A whole run takes about two and a half hours.

- **What fails a run.** It exits non-zero and names the harness on a harness that fails, one that times out, and one with a `kani::cover!` that no input reaches. Kani counts that last one as verified, because an assumption that leaves no input makes every assertion hold. A harness that failed is not also named for its covers.
- **Lost results.** When the driver dies or a harness has no result, the command keeps the results it read and runs each harness without one again, alone (`-j 1`, `--harness NAME --exact`, the same limit). A harness proved alone counts as proved, and the closing line names it. One with no result alone fails by name, with words that say the solver ended without an answer, most likely for want of memory. The crate's harnesses come from `cargo kani list`, which names the crate with `-p` from the workspace's manifest. Given the crate's own manifest, `cargo kani` would put its `[package.metadata.kani.flags]` on the command line, and `list` refuses a `cbmc-args` among them (odg's).
- **Memory.** On a shared machine, run under a memory and CPU cap, as any build of this workspace is: `systemd-run --user --scope` with `-p MemoryMax=`, `-p MemorySwapMax=0` and `-p CPUQuota=`. The `-j N` CBMC processes of one run share that cap. In a 20 GB scope, four heavy harnesses at once ran out of memory where two at a time were proved, so use `-j 2` there.
- **One harness.** `cargo kani --manifest-path crates/calc/Cargo.toml --harness <name>`. Use `--manifest-path`, not `-p`: Kani reads a crate's `[package.metadata.kani.flags]` only for a run pointed at that crate.
- **A counterexample.** Add `-Z concrete-playback --concrete-playback print`, without `-j`. Replay the values on the real code in a unit test before reporting a bug: a harness that assumes too little can fail on an input the code never gets.
- **Flags.** `cargo kani -j N` exits at once unless `--output-format=terse` is given too; `cargo xtask kani` passes both. `-j` and `--concrete-playback` cannot be used together. The lines about `use of an unstable feature` (`register_tool`) are Kani's own.

`integration-tests/xtask/it/code/kani/kani.rs` tests what the command decides without Kani: which crates, a skip, a crate that fails, an undeclared harness file and a run that could not start. It drives the runner that `prove_with` and `check_with` in `xtask/src/code/kani.rs` take.

## The version and the gate

Only Kani **0.68.0** is supported. The models and the words of the output change between releases, and a proof holds for the release it was checked with. Kani brings its own nightly toolchain; ordinary builds stay on stable. Install it with `cargo install --locked kani-verifier --version 0.68.0`, then `cargo kani setup`.

- **The `kani check` step.** The gate runs `cargo kani -Z unstable-options --only-codegen` on each crate with harnesses, into `<target>/kani`, so a harness that does not compile fails the gate. Clippy never sees `cfg(kani)` code, and the crate's `deny` lints do not reach a harness, which may assert and panic.
- **Skipped, not failed.** The step is skipped when `cargo kani --version` reports another version, and when Kani 0.68.0 was never set up. `cargo kani` runs its first-time setup, a download of about 485 MB, before anything else. So the step first looks for the folder `$KANI_HOME/kani-0.68.0`, or `~/.kani/kani-0.68.0`, and `cargo xtask kani` fails where it is missing.
- **A dependency's harnesses.** `cargo kani` builds the workspace crates a crate depends on with `cfg(kani)` as well. A harness file that does not compile stops the runs of every crate above its own.
- **CI.** The GitHub workflows do not install Kani, so their `kani check` step is skipped. A workflow that runs it installs Kani 0.68.0 and runs `cargo kani setup` before `cargo xtask ci`, caching `~/.kani` and `~/.cargo/bin/cargo-kani`.

## What Kani models

- **Floats.** `f64` is modelled bit for bit, with NaN, both infinities, subnormals and the two zeros: `kani::any::<f64>()` ranges over all 2^64 patterns. `+`, `-`, `*`, `/`, comparisons and casts are IEEE's.
- **Over-approximations.** `sin` and `cos` are over-approximated: `|sin(x)| <= 1` holds, and `sin(1)` in (0.841, 0.842) does not. `powi` and `powf` are too, with `x.powi(0) == 1.0` the only exact case. The float remainder `%` is too, so a fold after a remainder is proved for every remainder, and the remainder itself is tested.
- **Loops.** `#[kani::unwind(N)]` sets how many times Kani unrolls a loop, including the harness's own (iterating a `[f64; 8]` needs 9). A bound too low is reported as "unwinding assertion loop 0", which looks like a bug in the code. It is never a false proof.
- **The NaN check.** By default Kani fails a harness at every operation that produces a NaN, even when the code turns it into `#NUM!` on the next line. Only `--no-overflow-checks` turns it off, and it drops that check alone: an integer overflow and a division by zero still fail. `crates/calc/Cargo.toml` sets it for the proofs of its operators.

## Add a harness

1. Write it in the module's `kani_proofs.rs` under `kani-tests/`, and declare the file in the source if it is the module's first. A harness draws inputs from `kani::any()`, states with `kani::assume(...)` what the code may expect, and asserts the law.
2. Make the law two-sided: say when the function succeeds and when it must refuse, so that a function that always refuses fails. Put a `kani::cover!` on each result the harness claims to check.
3. State what holds in terms the code does not use. "Toward zero" is no `trunc()`: the result has the number's sign, is no further from zero, and is less than 1 from it.
4. Time it alone with `cargo kani --manifest-path ... --harness <name>`: about a minute at most, and never more than 200 seconds for a harness that is kept. If it does not finish, narrow the inputs, split it, or try `#[kani::solver(kissat)]`. When nothing helps, drop it and say why in the harness file's header.
5. A law that fails on the real code is a bug, and the task that proves it fixes it ([`AGENTS.md`](../AGENTS.md), "Reviews, fixes and proofs"). Get the counterexample, replay it in a unit test that fails, fix the code and record the change in [`gaps.md`](gaps.md). The harness then holds the fix.
6. Run `cargo xtask kani` on the crate, then the crate's targeted checks.

## Traps

What makes a proof time out, run out of memory or fail without a fault in the code. Each was measured on Kani 0.68.0.

**Covers**

- **A cover that short-circuits.** `kani::cover!(a && b, ...)` is split into one cover for each way to the call, and the way where `a` is false never satisfies it, so the harness fails. Join a cover's conditions with `&` and brackets. A `matches!` in a cover is split the same way.
- **`==` and `&` in a cover.** `&` binds before `==`: write `kani::cover!((x == Some(true)) & y, ...)`.
- **Match arms.** `Err(_) => assert!(...)` raises the warning `semicolon_in_expressions_from_non_local_macros` under Kani: write `Err(_) => { assert!(...); }`. The same holds for `kani::cover!`.
- **The harness's own panics.** An input must be one its type holds: `Duration::new(secs, nanos)` panics past the last second. A cover that overflows (`at + 3` at `usize::MAX`) fails the harness too. Both are the harness's faults.

**Numbers**

- **Symbolic floats and a second circuit.** A harness that computes `a * b` itself to compare with the code's `a * b` makes the solver show two multipliers equal, and it times out. State the answer from the classes of the operands instead. Keep a harness to one to three symbolic floats and at most one division.
- **A choice of operand kind.** `if kani::any() { a } else { b }` followed by a float operation times out, where one call for each kind takes seconds.
- **A division of 128 bits.** A quotient such as `part * room / wanted` over every memory does not finish. Split the range into harnesses that each finish.
- **A number drawn wider than its range.** `kani::assume` of a small range leaves the solver every bit of the type. Draw a column's letters as `usize::from(kani::any::<u16>())`, not as any `usize`.
- **Times to the nanosecond.** `as_nanos` is a product of 128 bits, and `Duration::from_nanos` a division of 64 bits. State a time's law in whole seconds.
- **A law stated with a count the code can change.** State it by the code's own list or constant, as `ALL.len()`, and bound the loops over it with room.

**Loops and memory**

- **A harness with no loop bound.** Without `#[kani::unwind(N)]` CBMC unrolls a loop until it sees it end, and some loops it never sees end. A comparison of a refusal's `&'static str` ran past 600 seconds with every solver, and in 5 seconds with a bound.
- **A loop inside a loop.** The inner loop is unrolled to its bound in each pass of the outer one. A symbolic length makes the bounds symbolic: write one harness for each length.
- **An unwind wider than the loops.** Every loop is unrolled to the bound, and a nested one to its square, so a margin costs time and memory.
- **A loop that ends by a division.** A loop whose count is the input's is bounded easily; one whose count follows from a quotient is not.
- **A list of a symbolic length made in the code.** Give such code a slice of fixed length, one harness for each length.
- **The drop of a type that holds itself.** A page or an XML node is dropped by glue that calls itself, unrolled at every level. One `diacraft_doc::Page::new` and its drop ran past 180 seconds.
- **A walk of a graph on an explicit stack.** Three nested loops over definitions and references ran past 300 seconds at three nodes. Unit tests hold such walks.
- **One memory for every harness of a run.** When the cap kills `kani-driver` itself, the run ends with `No exit code?`. `cargo xtask kani` then proves each harness without a result alone.

**The standard library**

- **The standard library's futex.** Making an `EvalCtx` or a `SheetReader`, each of which makes a hash map, reaches the foreign function `syscall`, which Kani does not support. The harness fails at once, whatever it asserts.
- **A thread-local whose value must be dropped.** A harness that can reach one, even on a path never taken, crashes Kani 0.68 at its compilation (`intrinsics.rs`, `catch_unwind`). Keep the value in a `ManuallyDrop` that its owner drops, as `Stage` in `crates/engine/src/io/disk/memory/turn.rs`.
- **The standard hash map.** Inserting two keys into a `HashMap` and reading one back did not finish in 300 seconds.
- **A text searched for a character.** `str::split_once` and `find` of a character scan the text a word at a time (`memchr`). A check of the same characters byte by byte takes seconds.
- **A search of a text for a text.** `str::contains` with the two-way searcher is out of reach even where one byte is symbolic.
- **A text through `trim`.** `str::trim` reads Unicode's table of blanks at each end, which costs tens of seconds for each length.
- **A text made by `str::from_utf8`.** Its length is unknown to the solver, so a `Vec` of that capacity has a symbolic size. Work on the bytes of a fixed array.
- **A text that is one of two, copied.** `std::str::from_utf8(&raw).unwrap_or("x").to_owned()` is not the text under Kani 0.68. Use `String::from_utf8(raw.to_vec())`.
- **Strings in a list the code sorts.** Sorting or keeping a part of symbolic `String`s ran CBMC out of 20 GB.
- **`format!` of a number.** It runs past 300 seconds. Take the arithmetic out of a message made with `format!` and prove that part.
- **`jiff`'s dates.** `Date::new` of a symbolic date ran past 300 seconds with every solver; unit tests hold it.
- **A sub-array binding in a slice pattern.** Kani refuses `let [a, b, kind @ ..] = *header`: name each element.
- **Solvers.** The default is CaDiCaL. `#[kani::solver(kissat)]` is often faster on a hard harness. Bitwuzla through CBMC 6.11 does not work.

## Laws that hold only in part

Each is a known limit by the owner's ruling, with the range in which the law holds.

| Code | The law holds |
|---|---|
| `diacraft_engine` `draw::relayout::turn::link_after` | Four quarter turns give a link's offset back where each coordinate puts the boxes apart or touching, or is under the smaller sum of half sizes. The harnesses assume that domain, and a unit test pins the limit. |
| `ui-egui` `ribbon::keytips::inside` | A box inside the screen keeps its place and size on a 1/64-point grid within 65,536 points. It fails far outside: coordinates near 1E29, widths below 1E-19, sizes near the largest `f32`. |
| `diacraft_engine` `draw::data_graphic::text_styles::picture_side` | Finite for every size up to 1E300 points, at most 337 for 1 to 200 points, never below 14. The setting gives 1 to 200 points. |
| `draw::data_graphic::legend` `lay_out` | The boxes and entries meet within 1 to 4 units in the last place, because the band and spacing are not powers of two. Nothing a person sees moves. |
| `ui-egui` `shape_data::columns` | The three columns lie side by side up to `f32` rounding: a row ending at 3,840 has its last column end at 3,840.002. |
| `ui-egui` `stencils::overlap` | The same either way round, and exact for boxes with area. A box of no area inside another overlaps it, which its caller wants. |

## Out of reach

Each function below did not finish within 600 seconds and 20 GB, or took more than the 200 seconds a kept harness may take. The way back is an extraction or a smaller form of the law.

| Crate | Out of reach | The way back |
|---|---|---|
| `metafile` | `emf::merge_pairs`, `emf::points`, `wmf::points`, `wmf::header`, the GDI state's `create` and `delete`, a raw bitmap's rows | Integer forms before `f64::from`, or the length law alone. |
| `scenejson` | `model::groups::check_cycles`, `model::images::dimensions`, `json::object`, the array walk, `capped_string` with a backslash | The colouring step and the segment step as functions of their own, and a byte walk of DiaCraft's own. |
| `data` | `iso_date`, `utf16`, `serial_date`, `delimited::read`, the round trip of column letters | Digits read from bytes, whole days, a smaller reader step; the round trip is proved as two halves. |
| `mxfile` | `model::passes::cost::nodes` monotone, the URI decode with escapes, eight Base64 characters | One level step proved monotone, and the sum by induction. |
| `sheetxml` | `as_version_1_0`, the cells map's law for every `usize` | A byte-level `stamped_rest(&[u8])`, and a closed form for each level. |
| `container` | The ZIP directory's extra-field walks, `row_extra_kept`, `local_extra_kept` | Smaller lengths: 12 bytes take about 290 seconds. |
| `route` | `state_index` and `Search::unpack` for line counts up to 2^16, `forced_bends` with the real table, `bucket_of`'s order | Smaller forms. |
| `engine` | `point_holds`, `band_of` beyond the eight scales, `turned_about`, `band_boxes`, `Shading::light`, `share_of`, `pins`, `first_met`, `legend` `lay_out`, `Definition::move_item`, `theme_of_rgb` and `rgb_of`, `open_range_formula`, `shown`, `layout::arrange` with a label, the colour channels, the Headings' move | Concrete and stubbed forms pass; `shown` and `arrange` take over the 200 seconds a kept harness may. |
| `ui-egui` | The key-tip placer on a grid, the Shape Data columns' bound, 2- and 3-letter addresses, `middle_cut`, `slug`, `trimmed`, the External Data sort, `in_list_order` | Byte-level steps without a `String`. Kani 0.68 compares symbolic `bool`s and a `String` inside an enum wrongly. |
