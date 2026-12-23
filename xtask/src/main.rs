//! Workspace tooling: `cargo xtask <command>`.
//!
//! Pure Rust (std, serde_json, toml, roxmltree and sha2). External tools (`cargo`, `git`, and `trunk` for `site --web`) run
//! through `std::process::Command`.
//! The checks live in the library (`lib.rs` and its modules); this file wires them to commands and
//! to the `ci` step list.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tooling casts bounded counts, sizes and generated coordinates"
)]

mod site;

use std::path::Path;
use std::process::ExitCode;

use xtask::ci::{Outcome, Step, names, run_steps};
use xtask::{
    cargo, code::fuzzcheck, code::i18n, code::kani, code::layers, code::sizes, code::stats, generators::icons, generators::langdata,
    generators::previews, generators::stencils, has_cargo_tool, layout, metadata, pages::commands, pages::docs_check, pages::help, pages::parity,
    release::assets, release::brands, release::deny, release::licenses, release::mcp, release::version, require_nextest, root, run,
};

const USAGE: &str = "\
usage: cargo xtask <command>

commands:
  ci [--list]     fmt --check, layout --deny, sizes --deny,
                  clippy -D warnings, fuzz check, kani check, test, doctest, assets, brands, docs, help check,
                  commands --check, i18n,
                  site, deny, licenses --check, parity --check, layers, stencils --check, previews --check, wasm (stops at the first
                  failure; prints
                  a `CI summary:` block). --list prints the names of the steps, one a line, and runs nothing
  test            the workspace tests under cargo-nextest (needed: `cargo install cargo-nextest --locked --version 0.9.152`), then the doctests
  fuzz-check      type-check every fuzz crate (a folder named fuzz, a `cargo-fuzz = true` line, or a dependency on libfuzzer-sys) with
                  `cargo check --all-targets --all-features` and `--cfg fuzzing` on the stable toolchain: no nightly, no sanitizer, no C++
                  build of libFuzzer (an empty stand-in library is named by CUSTOM_LIBFUZZER_PATH). Each crate's Cargo.lock is made from
                  the workspace's, again when that changes, and completed offline first (online only when that fails). Fails, naming the
                  target, when one does not compile, when a file in fuzz_targets is not a [[bin]] of its manifest, and for any Cargo.toml
                  that no step builds. Builds into <target>/fuzz-check
  kani [-j N | --list [--markdown | --write | --check | --write-table FILE | --check-table FILE]]
                  prove every Kani harness (a `kani_proofs` module a source file declares under `#[cfg(kani)]`, beside the code or under
                  kani-tests/) with `cargo kani` 0.68.0, N at a time (4 unless
                  given), each with a 1,500 s limit. Fails, naming the harness, on a failure, a timeout, or a `kani::cover!` no input reaches; fails
                  without Kani 0.68.0 (cargo install --locked kani-verifier --version 0.68.0, then cargo kani setup). Minutes: not part of ci,
                  which only compiles the harnesses (the `kani check` step: `cargo kani --only-codegen`, skipped without Kani 0.68.0).
                  Fails too when a harness file is not declared exactly once. --list: the crates and their `#[kani::proof]` attributes,
                  with no build and no Kani. --markdown prints them as a Markdown table, sorted by crate, with a total row. --write-table FILE
                  replaces the text between `<!-- generated: proofs -->` and `<!-- end generated -->` in FILE with that table. --check-table FILE
                  fails when the file's table differs. --write and --check do the same for docs/proofs.md, and fail when the scan finds fewer
                  crates with harnesses than the tree holds; `docs` runs that check too.
  help check | help --write
                  hold the help tree (`help/`) to the rules of its format with the parser the program reads it with: each topic reads within its limits and its
                  header is complete, ids are unique, named by their file, and none that was published is lost, every `topic:` link and `#anchor` resolves, every
                  `ctl:` names a ribbon control and every `cmd:` a registered command, every topic is in a section or `unlisted`, the tips table and the help map name
                  only controls, commands, places and topics that exist, the sites a link may open are the site's own, and the words follow the rules of `brands`;
                  each problem is printed as `file:line: what`. `check` then fails on a page of the website that is not what its topic makes. `--write` runs the check
                  and writes the website's help pages and guides (`site/help/`, `site/guides/`) and `help/published.txt`; run `site --write` after it. `help` alone is
                  this text
  langdata --cldr <DIR> --icu <DIR> [--i18n-source <FILE>] [--check]
                  write the five generated tables of `diacraft_doc::lang` (crates/doc/src/lang: lcid.rs, names.rs, quotes.rs, scripts.rs, weekdays.rs): LCID
                  numbers and language tags from ICU4C's locmap.cpp, English names of languages, quotation marks, likely scripts and the first day of each region's
                  week from Unicode CLDR's JSON, both data under the Unicode License V3 at the releases pinned in xtask/src/generators/langdata.rs. It reads folders you made
                  (docs/development.md) and fetches nothing; each source is checked first (CLDR version and licence, ICU licence, locmap.cpp's SHA-256).
                  --i18n-source refuses a CLDR release other than the one craft-i18n's data record names; --check writes nothing and fails naming each committed
                  table that is not what the sources give. Not part of ci
  icons [--check] [--root DIR]
                  import the outline icons and the filled icons of the pinned lists (assets/icons/*/manifest.toml) into editable master data: every listed file is read and
                  checked against its SHA-256, and every icon is parsed within budgets, before anything is written; a file outside the list, a brand mark,
                  an unsupported element or attribute or a file past a budget stops the import and leaves the last output. Offline: it reads the
                  repository alone, and the same inputs give the same bytes. --check writes nothing and fails when a committed output is out of date;
                  --root names another folder that holds the lists (tests)
  layers [--write | --table | --write-table FILE | --check-table FILE]
                  enforce the crate dependency layering (design section 6) and check that the crates table of docs/architecture.md is the
                  Markdown table of the workspace's crates (layer, crate name and Cargo.toml description), sorted by layer then name, of at
                  least as many crates as the workspace holds; --write writes that table into the page; --table prints it; --write-table
                  replaces the text between `<!-- generated: crates -->` and `<!-- end generated -->` in FILE, and --check-table fails when it differs
  layout [--root DIR] [--deny | --shrink] | --order | --fix-order FILE...
                  check where the sources, tests and proofs sit and what they hold: each file of unit-tests/, kani-tests/ and integration-tests/ is at
                  its mirror path and is compiled, the lines that declare a test or proof module name that path and come last, logic files hold no test
                  or proof code, no file is named mod.rs, a proptest block of a unit test names its seed file, a handwritten logic file holds one object
                  and items are in order. It prints the totals of each check and crate, and fails only when it
                  cannot read. --deny fails on a finding that no list of xtask/src/layout/exceptions holds, on an entry with nothing found at its
                  path and on an entry with no reason (each row is a path, a count and the reason the path may stay); --shrink lowers or drops the
                  entries of those lists that no longer apply, keeps their reasons, and writes a list that is not there, its rows with no reason;
                  --root checks the repository at DIR.
                  --order lists, for each Rust file, the items out of the order of sources (mod, use, macro_rules, const, types, impls, fns, then the
                  test and proof declarations) and the files the fixer would refuse, with totals; it fails only when it cannot read the files.
                  --fix-order rewrites each FILE in that order, each item with its comments and attributes, then runs rustfmt on it; a file it cannot
                  reorder surely is left as it was and fails the command. Generated files and files under fuzz/ are left alone
  sizes [--root DIR] [--deny | --shrink]
                  logic files over 600 lines and test files over 1,000 (generated files left alone) and source folders over 25 .rs files, against the
                  lists of xtask/src/layout/exceptions; the flags are those of layout
  assets          check that every asset file (anything under assets/ or samples/, and any file whose extension is an image,
                  icon, font, colour-profile, audio, video, PDF, CAD, metafile, diagram-document, drawing, graph, workbook,
                  dictionary or archive format) has a row in ATTRIBUTION.md, and that every Rust file a row names is in the repository
  brands          check that user-visible text (labels, params docs, MCP, packaging) names no other vendor's products; fails on
                  any file that names another project's brand, link or app id (a few listed lines excepted)
  i18n [extract|check|report]
                  the words of the ribbon and of Options, Language that are translated: `extract` writes `i18n/app/source.tsv` from the lookup macros of
                  `crates/ui-egui/src`, and `check` (the default) fails when that list is stale or when a word of the ribbon is written outside a macro
                  (`i18n/app/lint-allow.txt` lists the lines that may); `report` says, for each offered language, which rows of the list its
                  catalog lacks and which rows it holds that the list has not, and never fails
  docs            check ROADMAP.md and docs/*.md for repeated table rows and stacked status lines, and that only the nine scored docs
                  have a status line, which holds their review date alone (`> **Last reviewed:** YYYY-MM-DD`): no `Last updated`
                  date, no `**Change:**` list and no history, which git records. Then check every Markdown page against the
                  docs style guide (word limits by kind of page, internal ids, history, time words, nested parentheses):
                  a finding fails, except in a page that xtask/src/pages/docs_check/held-back.txt lists, where it is a
                  warning, printed by page and kind. Last, fail when the harness table of docs/proofs.md is not what
                  `kani --list --check` finds
  commands --write | --check
                  the command tables of docs/commands/, from the source: the engine's `cmd!` tables and the window's `UI_COMMANDS` (nothing is built).
                  --write writes each page's generated block and the index's count line, and creates a missing page; --check fails, naming each, on a
                  page that is not what the code makes, a module of the engine's commands on no page or on two (docs/commands/groups.tsv), an id that
                  appears twice, a page of the folder the map does not name, and a hand-written `Results` table that names an unknown id or leaves one out
  site [--write|--release|--web [--dist DIR] [--out DIR] [--app-out DIR] [--app-url URL] [--stencils DIR] [--module FILE]]
                  check the static website; --write refreshes generated links and metadata (the pages' links to the app take app_url of site.json); --release
                  also checks release settings; --web also makes the two sites the website is: the pages (site/ with its links to the app at app_url, or at
                  --app-url / DIACRAFT_APP_URL for a preview on this machine) in the pages' folder (--out, dist/site when none), and the web app
                  (`trunk build --release` in apps/diacraft-web, or the finished build in DIR) at the root of a folder of its own (--app-out, dist/app when
                  none) with its own _headers; and checks that: every file and link of the app, each file under the 25 MiB Cloudflare Pages
                  allows and the budget below it, no inline script or style, no shared memory, no network call in the glue, the registry's proof of the domain
                  at .well-known/mcp-registry-auth, its page for an address with no file (404.html), and each folder's _headers; the app's stencils/ holds the stencil files the stencil index names, of
                  their size and SHA-256, and no other (from the generator, run into the target folder, or from the folder it wrote, --stencils DIR), and
                  the module as cargo built it (under the target folder, or --module FILE) holds no function of the modules that build the stencils
                  outside the basic set
  deploy-check <BASE_URL> [<BASE_URL>]
                  after a deploy: for each site (the pages, then the app) fetch the start page, every file it loads and the pictures from BASE_URL with
                  `Accept-Encoding: br, gzip` (through curl), and say for each the status, Cache-Control, Content-Encoding and ETag, and whether a
                  second request with If-None-Match gets 304. Fails on a status that is not 200 (but for the 308 Pages sends `/x.html` to `/x` with,
                  which it follows once) and on a wrong Cache-Control (a file named by its
                  hash must be immutable for a year, any other must not be kept; for the app's site also the proof at /.well-known/mcp-registry-auth: 200, text/plain,
                  a record, the smallest stencil file of this tree's stencil index at /stencils/<name>: 200, kept for a year, of the index's size and SHA-256, and a stencil
                  file no release has: 404);
                  warns when a .wasm part or another text file comes back
                  uncompressed, or has no ETag. BASE_URL is https://host, or http://host:port for a server of your own
  web-dpr [DIR]   the built web app (DIR, or dist/app from `site --web`) in a headless Chrome or Chromium (the program on the PATH, or CHROME; extra
                  arguments in CHROME_ARGS) at device scale factors of 1, 1.5, 2 and 3, a phone-sized page at 3, and a running app that is resized: serves
                  DIR on a loopback port, drives the browser over the DevTools protocol (`Emulation.setDeviceMetricsOverride`), and fails when the canvas
                  has not its CSS size times the ratio in pixels, which is a window laid out for part of the page. Needs the browser, so it is no step of ci
  deny            cargo deny check licenses bans sources, then advisories (deny.toml; fails when cargo-deny is not installed; with no network
                  the advisories run against the copy of the database on the machine, and fail when there is none)
  licenses [--check]
                  write THIRD-PARTY-LICENSES.txt: every crate `diacraft` and `diacraft-cli` are built from on Linux, Windows and macOS (cargo tree and
                  cargo metadata per target), with its licence, the licence DiaCraft uses it under (MIT where offered) and each licence and NOTICE
                  text once, the standard text where a crate ships none; and THIRD-PARTY-LICENSES-WEB.txt: the same for the web build (`diacraft-web`
                  on wasm32-unknown-unknown), which the web app's window shows; --check fails when a crate has no text, a licence or a licence file is
                  outside deny.toml's list, a crate compiles C code that xtask/src/release/licenses/policy.rs does not name, or a file is out of date. Needs
                  the sources of every platform's crates, which cargo fetches (a network, once)
  mcp-server-json <SHA256SUMS.txt> [--out <server.json>]
                  write the entry of the MCP server in the official MCP Registry (name app.diacraft/diacraft): one mcpb package for each of the six
                  bundles of the release (`diacraft-mcp-<version>-<system>-<cpu>.mcpb`), by its address in the release and its SHA-256, read from the
                  release's SHA256SUMS.txt; to the file --out names, or to the standard output. Run it on the checkout of the release's tag, after
                  the release is published, then `mcp-publisher publish` (docs/releasing.md). Fails on sums that miss a bundle, name one twice or
                  are of another release. It publishes nothing
  parity [--check]
                  recompute the summary in docs/parity-checklist.md; --check fails when it is out of date, when the
                  file does not exist, when a line under `## Rows` (to the next `#` or `##` heading) that holds a `|`
                  is not a row it can read (or a header with its separator), and when there are no rows
  wasm            cargo clippy -D warnings --target wasm32-unknown-unknown for the crates of layer 5 or lower, ui-egui
                  and the web app (\"nothing to check\" until they exist)
  stats [--exact] count tests and lines per crate (--exact: ask the test harness via `-- --list`)
  stencils [--write | --out <DIR> | --check]
                  make the pre-built stencil files (one .diacraft-stencil for each built-in stencil outside the basic ones, and files.tsv, their table) and
                  the stencil index, by running apps/diacraft-stencil-gen: into <target>/stencils, with a copy beside each built diacraft, and the committed
                  index (crates/engine/stencil-index) made what the run wrote, with the stencil list of docs/stencils.md and the count line of README.md; or into
                  DIR, the index in DIR/index. Run it after a change of a stencil's masters or of the version, and to resolve a merge conflict in the index.
                  --check makes them twice and fails when a file differs between the runs, when the committed index is not what they wrote, naming each stale
                  stencil, or when the list or the count line is not what the index gives, naming each file
  previews [--check]
                  draw the pictures of the templates on the New screen from their recipes (crates/engine/src/template/previews.txt), by running
                  apps/diacraft-stencil-gen previews: each recipe made a drawing of its template with the template's own masters, drawn by DiaCraft's renderer
                  with no words, into crates/ui-egui/previews/<template>.png (a palette PNG at the tile's size and at twice it), the pictures no recipe draws
                  taken away, and the table the window reads them from (crates/ui-egui/src/backstage/template_previews/table.rs) written; refuses when the pictures pass
                  600,000 bytes together. Run it after a change of a recipe. --check writes nothing and fails, naming each, on a picture that is missing or
                  stale (within a shade), one no recipe draws, a table that is not the recipes' and pictures past the cap
  version [set X.Y.Z[-pre]]
                  print the workspace version, or set it (Cargo.toml and Cargo.lock)
";

/// `cargo xtask help <rest>`, with the website's own way of finishing a page (`site::finisher`).
fn help_command(rest: &[&str]) -> Result<(), String> {
    let root = root();
    let finish = site::finisher(&root)?;
    help::run(&root, rest, &*finish)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest: Vec<&str> = args.iter().skip(1).map(String::as_str).collect();
    let result = match args.first().map(String::as_str) {
        Some("ci") => cmd_ci(&rest),
        Some("test") => without_arguments("test", &rest, || cmd_test().and_then(|()| cmd_doctests())),
        Some("fuzz-check") => without_arguments("fuzz-check", &rest, || report("fuzz check", fuzzcheck::run())),
        Some("kani") => kani::parse_request(&rest).and_then(|request| match request {
            kani::Request::Prove(jobs) => report("kani", kani::prove(jobs)),
            kani::Request::List => kani::list(),
            kani::Request::ListMarkdown => kani::list_markdown(),
            kani::Request::WriteTable(file) => kani::write_table(&root(), std::path::Path::new(&file)),
            kani::Request::CheckTable(file) => kani::check_table(&root(), std::path::Path::new(&file)),
            kani::Request::WritePage => kani::write_page(&root(), kani::MIN_CRATES),
            kani::Request::CheckPage => kani::check_page(&root(), kani::MIN_CRATES),
        }),
        Some("langdata") => langdata::run(&root(), &rest),
        Some("icons") => icons::run(&root(), &rest),
        Some("layers") => cmd_layers(&rest),
        Some("layout") => layout::run(&root(), &rest),
        Some("sizes") => sizes::run(&root(), &rest),
        Some("assets") => without_arguments("assets", &rest, || assets::run(&root())),
        Some("brands") => without_arguments("brands", &rest, || brands::data::run_with_floor(&root())),
        Some("docs") => without_arguments("docs", &rest, || docs_check::cli(&root())),
        Some("commands") => commands::run(&root(), &rest),
        Some("i18n") => i18n::run(&root(), &rest),
        Some("site") => site::run(&root().join("site"), &rest),
        Some("deploy-check") => site::deploy_check(&rest),
        Some("web-dpr") => site::web_dpr(&root(), &rest),
        Some("deny") => without_arguments("deny", &rest, || report("deny", deny::run())),
        Some("licenses") => licenses::run(&root(), &rest),
        Some("mcp-server-json") => mcp::run(&root(), &rest),
        Some("parity") => cmd_parity(&rest),
        Some("wasm") => without_arguments("wasm", &rest, || report("wasm", cmd_wasm())),
        Some("stats") => cmd_stats(&rest),
        Some("stencils") => stencils::run(&rest),
        Some("previews") => previews::run(&rest),
        Some("version") => version::run(&root(), &rest),
        Some("help") if !rest.is_empty() => help_command(&rest),
        Some("-h" | "--help" | "help") | None => {
            print!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(format!("unknown command `{other}`\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Prints why a command that did not apply was skipped. A skip is not a failure.
fn report(name: &str, result: Result<Outcome, String>) -> Result<(), String> {
    match result? {
        Outcome::Ok => {}
        Outcome::Skipped(why) => println!("{name}: skipped ({why})"),
    }
    Ok(())
}

/// Runs `command`, which takes no argument: a word after its name is a slip (`docs --wirte`), and is refused before anything runs.
fn without_arguments(name: &str, rest: &[&str], command: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    if !rest.is_empty() {
        return Err(format!("usage: cargo xtask {name}"));
    }
    command()
}

fn cmd_parity(rest: &[&str]) -> Result<(), String> {
    match rest {
        [] => parity::run(&root()),
        ["--check"] => report("parity", parity::check(&root())),
        _ => Err("usage: cargo xtask parity [--check]".into()),
    }
}

fn cmd_stats(rest: &[&str]) -> Result<(), String> {
    match rest {
        [] => stats::run(&root(), false),
        ["--exact"] => stats::run(&root(), true),
        _ => Err("usage: cargo xtask stats [--exact]".into()),
    }
}

fn cmd_layers(rest: &[&str]) -> Result<(), String> {
    match rest {
        [] => {
            let report = cmd_layers_report();
            let page = metadata()
                .and_then(|meta| layers::page_table(&meta, layers::MIN_CRATES))
                .and_then(|table| layers::check_page(&root().join(layers::PAGE), &table))
                .map(|()| println!("OK: the crates table of {} is current.", layers::PAGE));
            match (report, page) {
                (Err(a), Err(b)) => Err(format!("{a}\n{b}")),
                (a, b) => a.and(b),
            }
        }
        ["--write"] => {
            let table = layers::page_table(&metadata()?, layers::MIN_CRATES)?;
            layers::write_table(&root().join(layers::PAGE), &table)
        }
        ["--table"] => {
            let table = layers::table_from_metadata(&metadata()?)?;
            print!("{table}");
            Ok(())
        }
        ["--write-table", file] => {
            let table = layers::table_from_metadata(&metadata()?)?;
            layers::write_table(Path::new(file), &table)
        }
        ["--check-table", file] => {
            let table = layers::table_from_metadata(&metadata()?)?;
            layers::check_table(Path::new(file), &table)
        }
        _ => Err("usage: cargo xtask layers [--write | --table | --write-table FILE | --check-table FILE]".into()),
    }
}

fn cmd_layers_report() -> Result<(), String> {
    let crates = layers::from_metadata(&metadata()?)?;
    println!("Dependency layering (design section 6)\n");
    println!("{:<28} {:<14} workspace deps", "crate", "layer");
    for c in &crates {
        let ws: Vec<String> = c
            .deps
            .iter()
            .filter(|d| d.workspace)
            .map(|d| {
                let k = match d.kind {
                    layers::DepKind::Normal => "",
                    layers::DepKind::Dev => " (dev)",
                    layers::DepKind::Build => " (build)",
                };
                format!("{}{k}", layers::short_name(&d.name))
            })
            .collect();
        println!("{:<28} {:<14} {}", c.name, layers::describe(layers::classify(&c.name)), ws.join(", "));
    }
    let violations = layers::check_workspace(&crates);
    println!();
    if violations.is_empty() {
        println!("OK: {} crates, no layering violations.", crates.len());
        Ok(())
    } else {
        println!("{} violation(s):", violations.len());
        for v in &violations {
            println!("  - {v}");
        }
        Err(format!("{} layering violation(s)", violations.len()))
    }
}

/// One `cargo clippy -D warnings` over the whole wasm set: the crates share one build, and `--keep-going` reports
/// every crate that fails rather than only the first. Clippy and not `cargo check`: the web app's browser code is
/// compiled by nothing else, WebAssembly aborts on a panic, and `check` runs none of the lints that forbid `unwrap`,
/// `expect` and `panic!` there. Skipped while no such crate exists.
fn cmd_wasm() -> Result<Outcome, String> {
    let set = layers::wasm_set(&layers::from_metadata(&metadata()?)?);
    if set.is_empty() {
        println!("wasm: nothing to check (no crate of layer 5 or lower, ui-egui or web app exists yet)");
        return Ok(Outcome::Skipped("nothing to check".into()));
    }
    let mut c = cargo();
    c.args(["clippy", "--target", "wasm32-unknown-unknown", "--keep-going"]);
    for pkg in &set {
        c.args(["-p", pkg]);
    }
    c.args(["--", "-D", "warnings"]);
    run(c, &format!("cargo clippy --target wasm32-unknown-unknown --keep-going ({} crates: {}) -- -D warnings", set.len(), set.join(", ")))?;
    println!("wasm32-unknown-unknown clippy: ok ({} crates: {})", set.len(), set.join(", "));
    Ok(Outcome::Ok)
}

/// The workspace's unit and integration tests, without examples (clippy still checks those).
/// nextest runs each test in its own process, in parallel across all test binaries.
fn cmd_test() -> Result<(), String> {
    const TARGETS: [&str; 3] = ["--lib", "--bins", "--tests"];
    require_nextest(has_cargo_tool("nextest"), || {
        let mut c = cargo();
        c.args(["nextest", "run", "--workspace"]).args(TARGETS);
        run(c, "cargo nextest run --workspace --lib --bins --tests")
    })
}

/// The doctests, which nextest doesn't run.
fn cmd_doctests() -> Result<(), String> {
    let mut c = cargo();
    c.args(["test", "--workspace", "--doc"]);
    run(c, "cargo test --workspace --doc")
}

/// A step that runs one cargo command.
fn cargo_step(args: &'static [&'static str]) -> Result<Outcome, String> {
    let mut c = cargo();
    c.args(args);
    run(c, &format!("cargo {}", args.join(" ")))?;
    Ok(Outcome::Ok)
}

/// `cargo xtask ci`: each step in turn, stopping at the first that fails. The summary lists every
/// step as ok or skip (with the reason); after a failure it names the step that failed and those that
/// did not run. `--list` prints the steps' names and runs none.
fn cmd_ci(rest: &[&str]) -> Result<(), String> {
    let list = match rest {
        [] => false,
        ["--list"] => true,
        _ => return Err("usage: cargo xtask ci [--list]".into()),
    };
    let steps: Vec<Step> = vec![
        ("fmt", Box::new(|| cargo_step(&["fmt", "--all", "--", "--check"]))),
        ("layout --deny", Box::new(|| layout::run(&root(), &["--deny"]).map(|()| Outcome::Ok))),
        ("sizes --deny", Box::new(|| sizes::run(&root(), &["--deny"]).map(|()| Outcome::Ok))),
        ("clippy", Box::new(|| cargo_step(&["clippy", "--workspace", "--all-targets", "--keep-going", "--", "-D", "warnings"]))),
        ("fuzz check", Box::new(fuzzcheck::run)),
        ("kani check", Box::new(kani::check)),
        ("test", Box::new(|| cmd_test().map(|()| Outcome::Ok))),
        ("doctest", Box::new(|| cmd_doctests().map(|()| Outcome::Ok))),
        ("assets", Box::new(|| assets::run(&root()).map(|()| Outcome::Ok))),
        ("brands", Box::new(|| brands::data::run_with_floor(&root()).map(|()| Outcome::Ok))),
        ("docs", Box::new(|| docs_check::cli(&root()).map(|()| Outcome::Ok))),
        ("help check", Box::new(|| help_command(&["check"]).map(|()| Outcome::Ok))),
        ("commands --check", Box::new(|| commands::run(&root(), &["--check"]).map(|()| Outcome::Ok))),
        ("i18n", Box::new(|| i18n::run(&root(), &["check"]).map(|()| Outcome::Ok))),
        ("site", Box::new(|| site::run(&root().join("site"), &[]).map(|()| Outcome::Ok))),
        ("deny", Box::new(deny::run)),
        ("licenses --check", Box::new(|| licenses::run(&root(), &["--check"]).map(|()| Outcome::Ok))),
        ("parity --check", Box::new(|| parity::check(&root()))),
        ("layers", Box::new(|| cmd_layers(&[]).map(|()| Outcome::Ok))),
        ("stencils --check", Box::new(|| stencils::run(&["--check"]).map(|()| Outcome::Ok))),
        ("previews --check", Box::new(|| previews::run(&["--check"]).map(|()| Outcome::Ok))),
        ("wasm", Box::new(cmd_wasm)),
    ];
    if list {
        print!("{}", names(&steps));
        return Ok(());
    }
    let (text, result) = run_steps(&steps);
    print!("{text}");
    result
}
