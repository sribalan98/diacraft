//! Dependency layering rules (AGENTS.md, "Architecture").
//!
//! The rule engine works on a small, metadata-independent model so it can be
//! unit-tested; `from_metadata` builds that model from `cargo metadata`.

mod class;
mod violation;

pub use class::Class;
pub use violation::Violation;

use serde_json::Value;
use std::fmt::Write as _;
use std::path::Path;

/// The marker before the generated crates table in a page.
pub const TABLE_START: &str = "<!-- generated: crates -->";
/// The marker after the generated crates table in a page.
pub const TABLE_END: &str = "<!-- end generated -->";
/// The page that holds the generated crates table, from the root of the repository.
pub const PAGE: &str = "docs/architecture.md";
/// The fewest crates the table of the repository lists, just under the workspace's members: a `cargo metadata` that lost crates fails the check.
pub const MIN_CRATES: usize = 45;

/// The layering table. Names are package names without the `diacraft-` prefix.
/// Crates added later are appended; the builder may split or merge crates, and the table follows. Each row has a crate in the workspace:
/// [`check_workspace`] refuses one that has none.
pub const TABLE: &[(&str, Class)] = &[
    // L0: unit-typed values, curves, theme colours, the formula parser and printer
    ("units", Class::Layer(0)),
    ("geom", Class::Layer(0)),
    ("color", Class::Layer(0)),
    ("formula", Class::Layer(0)),
    // L0, standalone: the bounded ZIP and XML layer of both package formats, OPC packages, EMF and WMF, spreadsheet
    // readers for data linking
    ("container", Class::Standalone),
    ("opc", Class::Standalone),
    ("metafile", Class::Standalone),
    ("data", Class::Standalone),
    // The one sort of the lists that are not hot: any crate may use it, and it uses none, so the web module holds one copy of the standard sort for them.
    ("sort", Class::Standalone),
    // The person's settings: `config.toml` through craft-settings and the files beside it, bounded and named. Below the engine so that its hostile-input parts have a fuzz
    // target of their own, and the engine, the window and the command line reach it through one crate.
    ("prefs", Class::Standalone),
    // The help layer: the format of the in-app help, its parser, catalogs, ranking and tables, with no DiaCraft type, so that it can move to craft-libs as `craft-help`.
    ("help", Class::Standalone),
    // The languages the window is offered in: the built-in catalogs, the current language, the lookups and the choice of a language from the system's preferences, with no DiaCraft type
    // and no window type, so that the window, the apps, the command line and the build tool reach one crate.
    ("i18n", Class::Standalone),
    // The desktop's system clipboard: one item in several formats, with each system's client behind a safe API, no DiaCraft type, so that it can move to craft-libs. The window takes
    // the item through a trait of its own and the desktop app hands it the client.
    ("clipboard", Class::Standalone),
    // L1: the document model and the font database
    ("doc", Class::Layer(1)),
    ("fonts", Class::Layer(1)),
    // L2: recalculation, text layout, graph layout, connector routing, the ShapeSheet XML codec
    // The spelling check over craft-proof: paragraphs, custom dictionaries and dictionary sources. It uses `doc` and `fonts` (layer 1) and the standalone
    // `container` and `prefs`, and no document model, so that the window's live check and the engine's walk share it.
    ("proof", Class::Layer(2)),
    ("calc", Class::Layer(2)),
    ("text", Class::Layer(2)),
    ("layout", Class::Layer(2)),
    ("route", Class::Layer(2)),
    // The ShapeSheet XML codec carved out of `vsdx`: the cells, sections and rows of a sheet as XML, for the VSDX package and the OpenDocument
    // one. It uses the document model (layer 1) and the container's XML tree (layer 0, standalone), so a format crate of layer 3 uses it.
    ("sheetxml", Class::Layer(2)),
    // L3: rendering and every file format
    ("render", Class::Layer(3)),
    ("vsdx", Class::Layer(3)),
    // The OpenDocument drawing (`.odg`): a file format like `vsdx`, so layer 3. It reads the package through the container
    // crate (layer 0); its reader and writer will use the model of layer 1 and never `vsdx`, a crate of its own layer.
    ("odg", Class::Layer(3)),
    // DiaCraft's own format (`.diacraft`): the package of the model. It uses the whole-model codec of layer 2 (`sheetxml`), the model (layer 1) and the
    // container (layer 0), and never `vsdx` or `odg`, crates of its own layer: no chain inside the layer.
    ("native", Class::Layer(3)),
    // The draw.io reader: a file format like the rest of this layer, so layer 3. It finds a drawing in a file, decodes its pages and reads them into the model
    // (layer 1) through the container (layer 0, standalone: the bounded XML tree and the bounded inflate), and never uses `vsdx`, `odg` or `native`, crates of its own layer: no chain
    // inside the layer. Import only: the engine opens these files, and nothing writes them.
    ("mxfile", Class::Layer(3)),
    ("scenejson", Class::Layer(3)),
    ("dot", Class::Layer(3)),
    ("graphml", Class::Layer(3)),
    ("bpmn", Class::Layer(3)),
    ("mermaid", Class::Layer(3)),
    ("vdx", Class::Layer(3)),
    ("svg", Class::Layer(3)),
    ("pdf", Class::Layer(3)),
    ("pptx", Class::Layer(3)),
    ("emf", Class::Layer(3)),
    // L5: sessions, undo, the command registry, guard, recovery, file I/O, macros
    ("engine", Class::Layer(5)),
    // L6: the egui interface and the MCP server
    ("ui-egui", Class::Layer(6)),
    ("mcp", Class::Layer(6)),
    ("testkit", Class::Testkit),
    // The base of the test helpers: the ZIP writer, the seeded streams and the memory probes, with no DiaCraft type, so that the standalone crates may take it too. It depends on no
    // workspace crate and is a dev-dependency of the others (the testkit takes it as a normal one).
    ("testkit-base", Class::TestBase),
    // L7: the desktop app, the CLI, the web build and tooling
    ("diacraft", Class::Exempt),
    ("cli", Class::Exempt),
    ("web", Class::Exempt),
    // The generator of the pre-built stencil files: a build tool that `cargo xtask stencils` runs, never shipped.
    ("stencil-gen", Class::Exempt),
    ("xtask", Class::Exempt),
];

/// Explicit orderings *within* a layer (earlier may be used by later). A crate may not use another of
/// its own layer until a chain here says it should. Add a chain here, with the reason, when it does. A chain names crates as
/// `TABLE` does (no `diacraft-` prefix), all of one layer, none twice, and no two chains order a pair both ways: `chain_problems`
/// checks that, as part of `check`, so a chain that would allow nothing, or too much, fails the layers step. Standalone crates count
/// as layer 0, and a chain may order them among themselves only: a standalone crate then uses the one before it and no other
/// workspace crate, and a layered crate is never in a chain with one.
///
/// `units` before `formula`: the formula crate keeps a number literal's unit as `diacraft_units::Unit`
/// and reads the suffixes with `parse_unit`, so the unit table lives in one place.
///
/// `render` before `svg` and before `pdf`: the walk of a page is written once, in `render`, and an export writer implements its `Target`
/// trait. The two writers do not use each other.
///
/// `render` before `emf`: the EMF writer of a copy's picture is one more `Target` of the same walk, as the SVG and PDF writers are, and
/// uses neither of them.
///
/// `text` before `calc`: `TEXTWIDTH` and `TEXTHEIGHT` are the size of the text laid out, so the evaluator lays it out with the text crate and does
/// not write a second layout. The text crate does not use `calc`.
///
/// `container` before `opc`: the bounded ZIP reader and writer and the bounded XML tree are shared by the VSDX package and the OpenDocument
/// package, so they live in one standalone crate that `opc` reads and writes its archives through. The container
/// crate knows nothing of OPC. The tabular input crate reads workbook parts and relationships through OPC.
pub const INTRA_LAYER_ORDER: &[&[&str]] =
    &[&["units", "formula"], &["render", "svg"], &["render", "pdf"], &["render", "emf"], &["text", "calc"], &["container", "opc", "data"]];

/// External crates that constitute a UI toolkit / windowing dependency. `craft-window` is in because
/// the workspace turns on its `egui` feature, which pulls egui into whoever depends on it.
pub const UI_CRATES: &[&str] = &["egui", "eframe", "egui_extras", "winit", "egui_kittest", "craft-ui", "craft-keymap", "craft-window", "rfd"];

/// Name prefixes of UI toolkit families: `egui` (egui-winit, egui-wgpu, egui_glow, egui_inspection,
/// egui_system_font_provider, egui_demo_lib, ...), `epaint` (epaint_default_fonts, ...) and `wgpu`
/// (wgpu-core, wgpu-hal, wgpu-types, ...). A prefix also matches a longer name that merely starts
/// with it, which can only report more.
pub const UI_PREFIXES: &[&str] = &["egui", "epaint", "wgpu"];

/// First layer allowed to use UI crates.
pub const UI_MIN_LAYER: u8 = 6;

/// A crate named like a UI toolkit that holds data and no toolkit, and the one crate below L6 that may use it, as
/// `(workspace crate without the prefix, dependency)`. `epaint_default_fonts` is the bytes of two typefaces (Hack and Ubuntu Light,
/// and three more behind a feature this workspace leaves off: NOTICE, and the lock test in `integration-tests/xtask/it/ci/workspace.rs`), and nothing in it
/// draws or opens a window. The `fonts` crate takes the first two through its functions, so that the font database has its last-resort faces
/// on every target, the web build included, with no dependency on layer 6. Add a pair here only for a data crate, with its reason.
pub const UI_EXCEPTIONS: &[(&str, &str)] = &[("fonts", "epaint_default_fonts")];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepKind {
    Normal,
    Dev,
    Build,
}

#[derive(Debug, Clone)]
pub struct Dep {
    pub name: String,
    pub kind: DepKind,
    /// `true` if the dependency is a workspace member.
    pub workspace: bool,
}

#[derive(Debug, Clone)]
pub struct Crate {
    pub name: String,
    pub deps: Vec<Dep>,
}

struct TableRow {
    rank: u8,
    layer: String,
    name: String,
    description: String,
}

fn intra_layer_allowed(from: &str, to: &str, chains: &[&[&str]]) -> bool {
    let (from, to) = (short_name(from), short_name(to));
    chains.iter().any(|chain| match (chain.iter().position(|n| *n == from), chain.iter().position(|n| *n == to)) {
        (Some(f), Some(t)) => t < f,
        _ => false,
    })
}

/// Is `dep` one that `krate` may use although it is named like a UI toolkit ([`UI_EXCEPTIONS`])?
fn ui_exception(krate: &str, dep: &str) -> bool {
    UI_EXCEPTIONS.contains(&(short_name(krate), dep))
}

pub fn short_name(pkg: &str) -> &str {
    pkg.strip_prefix("diacraft-").unwrap_or(pkg)
}

pub fn classify(pkg: &str) -> Option<Class> {
    let s = short_name(pkg);
    TABLE.iter().find(|(n, _)| *n == s).map(|(_, c)| *c)
}

fn is_ui_crate(name: &str) -> bool {
    UI_CRATES.contains(&name) || UI_PREFIXES.iter().any(|p| name.starts_with(p))
}

/// What is wrong with a list of intra-layer chains, one violation for each thing. A chain that orders nothing is a mistake that
/// would otherwise pass: a crate not in `TABLE` or not layered, crates of two layers, a name twice, fewer than two names, and two
/// chains (or a ring of them) that order a pair both ways, which would allow a dependency in both directions.
pub fn chain_problems(chains: &[&[&str]]) -> Vec<Violation> {
    let mut out = Vec::new();
    // Pairs `(a, b)`: some chain has `a` before `b`. Only chains with nothing wrong in them count.
    let mut before: Vec<(&str, &str)> = Vec::new();
    for chain in chains {
        let reasons = chain_reasons(chain);
        if reasons.is_empty() {
            for (i, a) in chain.iter().enumerate() {
                before.extend(chain.iter().skip(i + 1).map(|b| (*a, *b)));
            }
        }
        let label = chain.join(" before ");
        out.extend(reasons.into_iter().map(|reason| Violation::BadChain { chain: label.clone(), reason }));
    }
    // Close the pairs under "before": a pair in both orders is a cycle.
    loop {
        let more: Vec<(&str, &str)> = before
            .iter()
            .flat_map(|(a, b)| before.iter().filter(move |(c, _)| c == b).map(move |(_, d)| (*a, *d)))
            .filter(|p| !before.contains(p))
            .collect();
        if more.is_empty() {
            break;
        }
        for pair in more {
            if !before.contains(&pair) {
                before.push(pair);
            }
        }
    }
    let mut both: Vec<(&str, &str)> = before.iter().filter(|(a, b)| a < b && before.contains(&(*b, *a))).copied().collect();
    both.sort_unstable();
    for (a, b) in both {
        out.push(Violation::BadChain {
            chain: format!("{a} before {b}"),
            reason: format!("`{a}` is ordered before `{b}` and `{b}` before `{a}` by the chains together: each may use the other, both ways"),
        });
    }
    out
}

/// What is wrong with one chain by itself.
fn chain_reasons(chain: &[&str]) -> Vec<String> {
    let mut reasons = Vec::new();
    if chain.len() < 2 {
        reasons.push("a chain orders at least two crates, and this orders nothing".to_string());
    }
    let mut layers = Vec::new();
    let mut standalone = Vec::new();
    for (i, name) in chain.iter().enumerate() {
        // A chain names crates as `TABLE` does, without the `diacraft-` prefix: `intra_layer_allowed` compares them as written.
        match TABLE.iter().find(|(n, _)| n == name) {
            None => reasons.push(format!("`{name}` is not in TABLE (names are without the `diacraft-` prefix)")),
            Some((_, Class::Layer(l))) => layers.push(*l),
            Some((_, Class::Standalone)) => standalone.push(*name),
            Some(_) => reasons.push(format!(
                "`{name}` is not a layered crate: only a `Class::Layer` crate, or a standalone one among standalone ones, has an order within its layer"
            )),
        }
        if chain.iter().take(i).any(|earlier| earlier == name) {
            reasons.push(format!("`{name}` is in the chain twice"));
        }
    }
    // Standalone crates count as layer 0 and are ordered among themselves: one in a chain with a layered crate would let a standalone crate
    // use a layered one, or a layered crate of layer 0 use a standalone one.
    if !layers.is_empty() {
        for name in standalone {
            reasons.push(format!(
                "`{name}` is not a layered crate, and the chain holds layered ones: a standalone crate is ordered only among standalone ones"
            ));
        }
    }
    layers.sort_unstable();
    layers.dedup();
    if layers.len() > 1 {
        reasons.push(format!("the crates are of different layers ({layers:?}): a chain orders the crates of one layer"));
    }
    reasons
}

/// Check all rules. Returns violations sorted for stable output.
pub fn check(crates: &[Crate]) -> Vec<Violation> {
    check_with_chains(crates, INTRA_LAYER_ORDER)
}

/// [`check`] for the crates of the workspace itself, which hold every name of [`TABLE`]: a row that no crate has is a violation too, since a
/// crate made later under that name would take a layer that nobody chose for it.
pub fn check_workspace(crates: &[Crate]) -> Vec<Violation> {
    let mut out = check(crates);
    let empty = TABLE.iter().filter(|(name, _)| !crates.iter().any(|c| short_name(&c.name) == *name));
    out.extend(empty.map(|(name, _)| Violation::NoCrate { name: (*name).to_owned() }));
    out
}

/// [`check`] with the given intra-layer chains in place of `INTRA_LAYER_ORDER`.
pub fn check_with_chains(crates: &[Crate], chains: &[&[&str]]) -> Vec<Violation> {
    let mut out = chain_problems(chains);
    for c in crates {
        let Some(class) = classify(&c.name) else {
            out.push(Violation::Unregistered { krate: c.name.clone() });
            continue;
        };
        let layer = class.layer().unwrap_or(0);
        for d in &c.deps {
            // Self dev-dependencies (e.g. to enable features in tests) are fine.
            if d.name == c.name {
                continue;
            }
            // The base of the test helpers has one rule for every crate, the apps and the build tool included.
            if d.workspace && classify(&d.name) == Some(Class::TestBase) {
                out.extend(test_base_use(&c.name, class, d.kind));
                continue;
            }
            if class == Class::Exempt {
                continue;
            }
            if d.workspace {
                if class == Class::TestBase {
                    out.push(Violation::TestBaseHasWorkspaceDep { krate: c.name.clone(), dep: d.name.clone() });
                    continue;
                }
                if class == Class::Standalone {
                    // Another standalone crate that a chain orders before this one, and nothing else.
                    let ordered = classify(&d.name) == Some(Class::Standalone) && intra_layer_allowed(&c.name, &d.name, chains);
                    if !ordered {
                        out.push(Violation::StandaloneHasWorkspaceDep { krate: c.name.clone(), dep: d.name.clone() });
                    }
                    continue;
                }
                match classify(&d.name) {
                    // Unregistered deps are reported on their own entry.
                    None => {}
                    Some(Class::Testkit) if d.kind != DepKind::Dev => {
                        out.push(Violation::TestkitAsNormalDep { krate: c.name.clone() });
                    }
                    // The testkit as a dev-dependency is how tests use it.
                    Some(Class::Testkit) => {}
                    Some(dc) => {
                        let to = dc.layer().unwrap_or(u8::MAX);
                        if to >= layer && !(to == layer && intra_layer_allowed(&c.name, &d.name, chains)) {
                            out.push(Violation::Upward {
                                krate: c.name.clone(),
                                dep: d.name.clone(),
                                from: layer,
                                to: if to == u8::MAX { 7 } else { to },
                                kind: d.kind,
                            });
                        }
                    }
                }
            } else if layer < UI_MIN_LAYER && is_ui_crate(&d.name) && !ui_exception(&c.name, &d.name) {
                out.push(Violation::UiBelowL6 { krate: c.name.clone(), dep: d.name.clone(), layer });
            }
        }
    }
    out.sort_by_key(|v| v.to_string());
    out.dedup();
    out
}

/// Why `krate`, of `class`, may not take the base of the test helpers as a `kind` dependency: a dev-dependency is open to every crate, and a
/// normal one to the testkit alone.
fn test_base_use(krate: &str, class: Class, kind: DepKind) -> Option<Violation> {
    let allowed = kind == DepKind::Dev || (class == Class::Testkit && kind == DepKind::Normal);
    (!allowed).then(|| Violation::TestBaseAsNormalDep { krate: krate.to_owned() })
}

/// Build the model from `cargo metadata --format-version 1 --no-deps`.
pub fn from_metadata(meta: &Value) -> Result<Vec<Crate>, String> {
    let pkgs = meta["packages"].as_array().ok_or("metadata: no packages array")?;
    let members: Vec<&str> = pkgs.iter().filter_map(|p| p["name"].as_str()).collect();
    let mut out = Vec::new();
    for p in pkgs {
        let name = p["name"].as_str().ok_or("package without name")?.to_owned();
        let mut deps = Vec::new();
        for d in p["dependencies"].as_array().into_iter().flatten() {
            let dname = d["name"].as_str().unwrap_or_default().to_owned();
            let kind = match d["kind"].as_str() {
                Some("dev") => DepKind::Dev,
                Some("build") => DepKind::Build,
                _ => DepKind::Normal,
            };
            let workspace = members.contains(&dname.as_str()) || d["path"].is_string();
            deps.push(Dep { name: dname, kind, workspace });
        }
        out.push(Crate { name, deps });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// The packages that must build for wasm32: every crate of layer 5 or lower (standalone ones
/// included), the egui shell, and the web app (its wasm-only code is compiled by nothing else).
pub fn wasm_set(crates: &[Crate]) -> Vec<String> {
    crates
        .iter()
        .filter(|c| match classify(&c.name) {
            Some(Class::Layer(l)) => l <= 5 || short_name(&c.name) == "ui-egui",
            Some(Class::Standalone) => true,
            _ => short_name(&c.name) == "web",
        })
        .map(|c| c.name.clone())
        .collect()
}

pub fn describe(class: Option<Class>) -> String {
    match class {
        Some(Class::Layer(l)) => format!("L{l}"),
        Some(Class::Standalone) => "L0 standalone".into(),
        Some(Class::Testkit) => "testkit".into(),
        Some(Class::TestBase) => "test base".into(),
        Some(Class::Exempt) => "exempt".into(),
        None => "UNREGISTERED".into(),
    }
}

fn table_rows(meta: &Value) -> Result<Vec<TableRow>, String> {
    let packages = meta["packages"].as_array().ok_or("metadata: no packages array")?;
    let members: Option<Vec<&str>> = meta["workspace_members"].as_array().map(|ids| ids.iter().filter_map(Value::as_str).collect());
    let mut rows = Vec::with_capacity(packages.len());
    for package in packages {
        if let Some(members) = &members {
            let id = package["id"].as_str().unwrap_or_default();
            if !members.contains(&id) {
                continue;
            }
        }
        let name = package["name"].as_str().ok_or("package without name")?.to_owned();
        let description = package["description"]
            .as_str()
            .filter(|text| !text.trim().is_empty())
            .ok_or_else(|| format!("{name}: no description in its Cargo.toml"))?
            .to_owned();
        let class = classify(&name);
        let rank = match class {
            Some(class) => class.layer().unwrap_or(7),
            None => u8::MAX,
        };
        rows.push(TableRow { rank, layer: describe(class), name, description });
    }
    rows.sort_by(|a, b| a.rank.cmp(&b.rank).then_with(|| a.name.cmp(&b.name)));
    Ok(rows)
}

fn markdown_cell(text: &str) -> String {
    text.replace('|', "\\|").replace(['\n', '\r'], " ")
}

/// The Markdown table of every workspace member: its layer, name and the description in its `Cargo.toml`.
pub fn table_from_metadata(meta: &Value) -> Result<String, String> {
    Ok(markdown_table(table_rows(meta)?))
}

/// The table of [`table_from_metadata`] for the page, refused when it lists fewer than `floor` crates.
pub fn page_table(meta: &Value, floor: usize) -> Result<String, String> {
    let rows = table_rows(meta)?;
    if rows.len() < floor {
        return Err(format!("{PAGE}: cargo metadata gave {} workspace crates, fewer than the {floor} the workspace holds", rows.len()));
    }
    Ok(markdown_table(rows))
}

fn markdown_table(rows: Vec<TableRow>) -> String {
    let mut out = String::from("| Layer | Crate | Description |\n|---|---|---|\n");
    for row in rows {
        // Writing to a `String` cannot fail.
        let _ = writeln!(out, "| {} | `{}` | {} |", row.layer, markdown_cell(&row.name), markdown_cell(&row.description));
    }
    out
}

/// Replaces the text between `TABLE_START` and `TABLE_END` in `text` with `table`.
pub fn replace_table(text: &str, table: &str) -> Result<String, String> {
    let start = text.find(TABLE_START).ok_or_else(|| format!("missing `{TABLE_START}`"))? + TABLE_START.len();
    let end = text
        .get(start..)
        .and_then(|rest| rest.find(TABLE_END))
        .map(|at| start + at)
        .ok_or_else(|| format!("missing `{TABLE_END}` after `{TABLE_START}`"))?;
    let before = text.get(..start).unwrap_or_default();
    let after = text.get(end..).unwrap_or_default();
    let table = table.trim_end_matches(['\n', '\r']);
    Ok(format!("{before}\n{table}\n{after}"))
}

fn read_table_page(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Rewrites the generated crates table between the markers in `path`.
pub fn write_table(path: &Path, table: &str) -> Result<(), String> {
    let text = read_table_page(path)?;
    let new = replace_table(&text, table).map_err(|e| format!("{}: {e}", path.display()))?;
    std::fs::write(path, new).map_err(|e| format!("{}: {e}", path.display()))
}

/// Fails when the generated crates table between the markers in `path` differs from `table`.
pub fn check_table(path: &Path, table: &str) -> Result<(), String> {
    if is_current(path, table)? {
        Ok(())
    } else {
        Err(format!("{}: the generated crates table is out of date; run `cargo xtask layers --write-table {}`", path.display(), path.display()))
    }
}

/// The check of the page that `cargo xtask layers` runs: fails when the table between the markers in `path` differs from `table`.
pub fn check_page(path: &Path, table: &str) -> Result<(), String> {
    if is_current(path, table)? {
        Ok(())
    } else {
        Err(format!("{}: the generated crates table is out of date; run `cargo xtask layers --write`", path.display()))
    }
}

/// Whether the text between the markers in `path` is `table`.
fn is_current(path: &Path, table: &str) -> Result<bool, String> {
    let text = read_table_page(path)?;
    let new = replace_table(&text, table).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(new == text)
}
