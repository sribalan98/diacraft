# Code conventions

Logic, tests and proofs live apart. Each file holds one object or one operation, in a fixed order. Functions and files stay small, and every exception gives its reason.

[`AGENTS.md`](../AGENTS.md) holds the rules that come first, such as "Never crash" and the crate layers.

## 1. Where code lives

| Kind | Lives in | Declared by |
|---|---|---|
| Logic | `crates/<crate>/src/<object>.rs`, plus `src/<object>/` for its parts | `mod <object>;` |
| Unit tests of a source file | `unit-tests/<source path without .rs>/tests.rs`, for example `unit-tests/crates/engine/src/draw/connect/beside/tests.rs` | the last lines of the source file (below) |
| More unit-test files of that source file | beside it: `unit-tests/<source path without .rs>/<topic>.rs` | `tests.rs` (`mod <topic>;`) |
| Kani harnesses of a source file | `kani-tests/<source path without .rs>/kani_proofs.rs` | the last lines of the source file (below) |
| Public-API tests of a crate | `integration-tests/crates/<crate>/it/main.rs`, its modules grouped by area: `it/<area>.rs` plus `it/<area>/<file>.rs` | the crate's manifest: `[[test]] name = "it"`, `path = "../../integration-tests/crates/<crate>/it/main.rs"`; `autotests = false` |
| Their helpers | `integration-tests/crates/<crate>/it/support/` | `main.rs` |
| Helpers for a crate's unit tests | `unit-tests/crates/<crate>/test_support.rs` | the crate root: `#[cfg(test)] #[path = "..."] mod test_support;` |
| Seams other crates' tests need | the same file, made `pub` | `#[cfg(any(test, feature = "test-support"))] #[path = "..."] pub mod test_support;` |
| Test helpers with no DiaCraft types, for many crates | `crates/testkit-base`, a dev-dependency only | |
| Document and session builders for many crates | `crates/testkit`, a dev-dependency only | |
| Proptest seeds of integration tests | `integration-tests/crates/<crate>/proptest-regressions/<area>/<file>.txt`, where proptest looks: one folder above `it/` | |
| Proptest seeds of unit tests | `<test file>.proptest-regressions`, beside the test file | the block's config (below) |
| Fuzz targets | `crates/<crate>/fuzz/`, a cargo workspace of its own | `fuzz/Cargo.toml` |
| Generated code and its data | beside the code that uses it, written by a command of `xtask` | section 9 |

`apps/` and `xtask/` follow the same rules: `unit-tests/apps/diacraft/src/...`, `integration-tests/apps/diacraft-cli/it/`, `integration-tests/xtask/it/`.

**Proptest seeds of unit tests.** The block's config names the place: `failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions")))`. `cargo xtask layout` requires it.

**Integration tests by area.** An area file (`it/<area>.rs`) may hold tests beside its `mod` lines. A crate with more than 25 integration-test files groups them in area folders named after its top-level source modules (`it/draw/`, `it/stencil/`). An area over 25 files gets sub-areas. A test's name gains its area: `connectors::x` becomes `draw::connectors::x`.

**The two declaration lines.** A source file that has tests or proofs ends with:

```rust
#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/beside/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/connect/beside/kani_proofs.rs"]
mod kani_proofs;
```

- The path is relative to the folder of the source file, and must be a string literal. `cargo xtask layout` checks that it is the file's mirror path.
- The module keeps the name `tests` (or `kani_proofs`). Tests keep their names (`crate::draw::beside::tests::x`) and see the private items of `beside`.
- A test of an object's private items must sit in that object's folder. When an object moves to its own file, its tests move to its own mirror folder.

**A logic file holds no test or proof code.** Its only test lines are the declarations above. It has no `#[cfg(test)]` function, field, import or statement. A test hook in a logic file is a call into a module that the crate root declares twice: a shipped twin whose calls do nothing, and the tests' twin under `unit-tests/`. The hook goes in a twin named by its job, such as the engine's `fault` and `tally`, or in the crate's `test_support`, as the window crate's work counts do.

**Mirror folders.** `unit-tests/crates/engine/src/draw/behavior/actions/tests.rs` sits beside the folders `actions/apply/`, `actions/own/` and `actions/label/`.

- The mirror keeps `src/`. `lib.rs` maps to `.../src/lib/`, `main.rs` to `.../src/main/`.
- The folder of `draw.rs` is also the parent of the folders of `draw/`'s files. It holds `draw.rs`'s own test files and one subfolder per child file.
- A test file never takes a child module's name.
- A folder in a tree with no source file behind it is an error.

**A helper that takes a `Session` stays out of `testkit`.** `testkit` depends on the engine. In the engine's own unit tests it would bring a second `diacraft_engine`, whose types differ. `Session` helpers go to `integration-tests/crates/engine/it/support/` and the engine's `test_support`.

## 2. One object per file

- **An object** is a struct, enum, union or trait with an `impl` block in its file. Each object has its own file, holding the type and all its impls, inherent and trait.
- Plain data types without methods (a field enum, an error enum, a parameter struct) stay in the file of the object that uses them.
- A complex object becomes a folder: `<object>.rs` (the type, `pub use`, short docs) plus `<object>/<part>.rs` for its parts. Open the folder and see the object's types and all its code.
- A file with no object holds one operation: a command group, an algorithm, a table. Its `//!` first line names it in one sentence. If the sentence needs "and", split the file.
- Write `<object>.rs` beside `<object>/`. No `mod.rs`.
- At most 25 `.rs` files directly in one folder (section 4). Group by sub-concept beyond that.
- No grab-bag names: `util`, `helpers`, `misc`, `common`, `shared`. Name the job.
- A format crate keeps `read/` and `write/` at the top, with object and concept folders inside.
- Engine commands stay in `cmd/`, grouped by the object they act on.
- Solution features (Schedule, Shape Reports, Garden, Electrical Panel, Floor Plan) live under the engine's `solutions/`.

**What is checked.** `cargo xtask layout` fails on a handwritten logic file that holds two objects or more, and on a file named `mod.rs`. It does not count the objects of test files and generated files. The rest of this section is read in review.

**Reuse before you write.** A helper that two crates need lives once, in the lowest layer both use (`cargo xtask layers`), in an existing crate. Never copy it. Look first in the engine's `cmd::params` for command parameters, `diacraft_units` for units and lengths, `diacraft_color` for hex colours, `diacraft_doc::splitmix64` for seeded random numbers and `diacraft_testkit` for test documents and packages.

## 3. Order inside a file

Every source file follows this order:

1. `//!` docs, then inner attributes (`#![...]`).
2. `mod` declarations, the file's table of contents, `pub mod` first.
3. `use` lines: `pub use` first, then `use`. rustfmt sorts them.
4. `macro_rules!`: Rust needs a macro before its first use in the file.
5. `const` and `static` items, `thread_local!`.
6. Types: the file's object first, then the plain data types it uses; type aliases. The fixer keeps the order of the types as written, so the writer puts them in order.
7. `impl` blocks: inherent first, then trait impls, in the order of the types.
8. Free functions: public entry points first, then the helpers they call, in reading order. The fixer keeps the order of the functions as written.
9. The test and proof declarations, last.

`cargo xtask layout --fix-order` puts the items of a file in this order. It keeps each item's doc comments and attributes with it, and never moves a `macro_rules!` past a use.

## 4. Size

| What | Limit | Checked by |
|---|---|---|
| Function | 80 lines of code | clippy's `too_many_lines` |
| Function | cognitive complexity 30 | clippy's `cognitive_complexity` |
| Arguments | 7 (use a parameter struct beyond that) | clippy's `too_many_arguments` |
| Logic file | 600 lines | `cargo xtask sizes` |
| Test, proof or `testkit` file | 1,000 lines | `cargo xtask sizes` |
| Folder | 25 `.rs` files | `cargo xtask sizes` in `src/`, `cargo xtask layout` in `it/` |

- A function counts its lines of code as clippy's `too_many_lines` does: the lines between the braces of its body that hold code. Blank lines, lines that hold only a comment and the two braces do not count, nor do the signature, attributes and doc comments. A line that holds code and a comment counts.
- A file counts every line, as `cargo xtask sizes` does. A folder of `src/` counts the handwritten `.rs` files directly in it, a folder of `it/` every `.rs` file.
- Split a long function by its phases: one private function per phase, called in order.
- When your change takes an existing function past 80 lines of code, put the part you add in a separate function.
- A function that is one table may pass 80 lines of code, with `#[expect(clippy::too_many_lines, reason = "...")]`. The reason names the kind: a command, drawing, message, value, rule or builder table, or a table of test cases. Any other long function is split.
- A generated file is exempt from the file limits. Its generator writes `#![allow(clippy::too_many_lines, reason = "a generated table")]` at the head of a file whose tables are long. Data files have no limit.
- A file or folder over its limit stays only while a list of `xtask/src/layout/exceptions/` holds it (section 10). The lists only shrink.

## 5. Lint allowances

- Every allowance gives its reason. Clippy's `allow_attributes_without_reason` fails an `allow` or `expect` without one.
- An allowance on an item is `#[expect(lint, reason = "...")]`. It fails once nothing needs it: rustc's `unfulfilled_lint_expectations` is an error under `-D warnings`. Clippy's `allow_attributes` fails an outer `#[allow]`.
- Where one feature set or target does not fire the lint, the `expect` stands under `cfg_attr` with the builds that fire it, as in `#[cfg_attr(not(test), expect(dead_code, reason = "..."))]`.
- An inner `#![allow]` at the root of a crate or a file stays allowed, with its reason: `allow_attributes` does not check inner attributes.
- No `unwrap_used`, `expect_used` or `panic` allowance inside `#[cfg(test)]` code: `clippy.toml` already allows them there.
- **Crate roots.** A shipped root (library, program, build script) denies the six lints of "Never crash" and forbids `unsafe_code`. The test `integration-tests/xtask/it/ci/lints.rs` fails on a root without them, and on a root `#![allow]` of one of them.
- An integration-test binary's `main.rs` allows `unwrap_used`, `expect_used` and `panic`, because its helper functions are not `cfg(test)` code.
- **Casts.** The cast lints (`cast_possible_truncation`, `cast_sign_loss`, `cast_precision_loss`) are at `deny`. A checked range keeps its `expect` with the range as the reason.
- Some crate roots, and some test binaries' `main.rs`, allow the three cast lints for the whole crate, with their reason. Clippy checks no cast of such a crate. A new crate root takes no crate-wide cast allowance, and the existing ones may only go.
- No `dead_code` allowance in logic, but under `cfg_attr` where one target leaves an item unused. Use the item or delete it. A build script that includes a source file of its crate and uses part of it has a plain `#[expect(dead_code, reason = "...")]` on that module, because no `cfg` names a build script (`crates/help/build.rs`).
- `approx_constant`: a generator writes it into its file's header. Handwritten code names the constant (`std::f64::consts::PI`).

## 6. Visibility

- Keep tested items private: the unit tests are a child module and see them.
- An item another module of the crate uses is `pub(crate)`. Use the narrowest visibility the logic needs. Never widen it for a test.
- Other crates' tests reach internals only through the crate's `test_support` module. A seam that sets private fields is the exception: it lives in a `seams` child module of its object's file, declared behind `#[cfg(any(test, feature = "test-support"))]`. No `#[doc(hidden)] pub` for tests.

## 7. Names

- Files: the snake_case noun of the object (`label`, `page_index`). A verb when the file is one operation (`flatten`, `recalc`).
- Tests and Kani harnesses: a sentence of the behaviour (`a_locked_shape_ignores_a_move`).
- No task ids or ruling ids in names or comments. A comment may cite the id of a spec rule: it leads to the spec.

## 8. Comments

- `//!` module doc: the object or operation in one sentence, then at most 10 lines. Detail goes to `docs/` or the specs.
- `///` on each public item: the first sentence says what it is or does.
- No history ("since", "older builds", "used to"). Git keeps history.
- Say why, not what.

## 9. Data and generated code

- Tables made from the specs or from pinned lists are generated and committed. `cargo xtask icons` writes the icon outlines of `crates/engine/src/stencil/icon_data/`. [Development](development.md), "Files a command writes", lists every such command.
- A generated file starts with `// @generated by <tool>; do not edit.`, or the data format's comment form. The checks know it by a comment at its head that says a tool wrote it. Its generator lives in the repository.
- The command that writes a file has a `--check`, which fails when the committed file is not what it writes. The gate runs `stencils --check` and `previews --check` as steps, and `icons --check` in a test. Run `langdata --check` after a change to its input.
- Data and generated files are exempt from sections 2 to 4 and from the mirror: the layout and size checks skip a generated file.
- Test vectors that are pure data are TSV files, read with `include_str!` and `diacraft_testkit_base::tsv`.
- A TSV file under `unit-tests/` or `integration-tests/` may cite spec ids in a first column named `id`, which names the failing row, and in `#` comments. The public export strips both, so a test reads that column only with `Row::id`, which is empty there.
- Test data is small, and written by hand or by our code.
- An `include_str!` or `include_bytes!` of a file in another folder uses `concat!(env!("CARGO_MANIFEST_DIR"), ...)`, so a move does not change the path. Test data that sits beside its test file and moves with it uses a plain relative path.
- A test never parses its own source file.

## 10. Checks

Each rule below fails a step of `cargo xtask ci` ([Development](development.md), "The gate").

| What | Where it is set | The step that fails |
|---|---|---|
| The format of the code | `rustfmt.toml` | `fmt` |
| Function length (section 4) | `too-many-lines-threshold = 80` in `clippy.toml`; `too_many_lines` at `deny` | `clippy` |
| Complexity and arguments (section 4) | `cognitive-complexity-threshold = 30` in `clippy.toml`; `cognitive_complexity` and `too_many_arguments` at `deny`, the second at clippy's limit of 7 | `clippy` |
| Reasons, `expect` and casts (section 5) | `allow_attributes_without_reason`, `allow_attributes` and the three cast lints at `deny` | `clippy` |
| "Never crash" and imports | the six lints of [`AGENTS.md`](../AGENTS.md) and `wildcard_imports` at `deny`, `unsafe_code` at `forbid`; tests may unwrap, expect and panic (`clippy.toml`) | `clippy` |
| The lints reach every crate (section 5) | `[lints] workspace = true` in each manifest; the deny list and `forbid` in each shipped root | `test`: `integration-tests/xtask/it/ci/lints.rs` |
| File and folder sizes (section 4) | the limits in `xtask/src/code/sizes.rs` | `sizes --deny` |
| Places of tests, proofs and seeds; test code in logic files; one object per file; no `mod.rs`; the item order (sections 1 to 3) | the checks in `xtask/src/layout/` | `layout --deny` |
| Which crate may use which | `TABLE` in `xtask/src/code/layers.rs` | `layers` |
| Every Kani harness compiles | the `#[cfg(kani)]` declarations (section 1) | `kani check`, skipped on a machine without Kani 0.68.0 |

- The lints sit in `[workspace.lints.clippy]` and `[workspace.lints.rust]` of the root `Cargo.toml`. The `clippy` step runs `cargo clippy --workspace --all-targets --keep-going -- -D warnings`, so a warning fails too.
- The `wasm` step runs clippy again for `wasm32-unknown-unknown`, on the crates of layer 5 or lower, the window and the web app. No step runs clippy for Windows or macOS code.
- The fuzz crates are workspaces of their own. The `fuzz check` step compiles them and checks their format. Clippy, `layout` and `sizes` do not read them.
- `cargo xtask help` reads every `cmd!` table of a logic file under `crates/engine/src/cmd`, at any depth. CodeQL's `paths-ignore`, `cargo xtask brands`, `cargo xtask stats` and the export treat the three trees as test code.

`cargo xtask sizes --deny` and `cargo xtask layout --deny` fail on a finding that the lists in `xtask/src/layout/exceptions/` do not hold. They also fail on an entry with nothing found at its path, until `--shrink` drops it. Each row is a path, a count and the reason the path may stay; the commands fail on a row with no reason, and `--shrink` keeps the reasons of the rows it lowers. The lists only shrink. Whoever writes or reviews a change checks the rest by reading.

**When a list fails.** Change the code, never add a row or raise a count:

- A file over its size: split it by its parts (section 2), or move tests to a file of their own.
- A layout finding: move the file to its mirror path, give the object a file of its own, or run `cargo xtask layout --fix-order <file>` for the item order.
- An entry with nothing found at its path: run `cargo xtask layout --shrink` or `cargo xtask sizes --shrink` and commit the lists it writes.
- An entry above what is found fails nothing, and the report names it. After a change that shortens a listed file, run `--shrink` to lower its entry.

## 11. Editors

The trees sit outside each crate's folder, so rust-analyzer analyses them only with its `vfs.extraIncludes` setting. `.vscode/settings.json` sets it for VS Code. In other editors, each person sets it once, with absolute paths, in the editor's own settings: [`docs/development.md`](development.md) says how. A project `rust-analyzer.toml` does not apply it. cargo, nextest, clippy, rustfmt and Kani need no setting.
