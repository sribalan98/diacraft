//! `cargo xtask stats`: tests and lines of Rust per crate. A crate's row counts its folder and the root test trees that mirror it
//! (`unit-tests/<crate>`, `integration-tests/<crate>`, `kani-tests/<crate>`). A Kani module file (a harness file `kani_proofs.rs`, or a file that only
//! `#[cfg(kani)]` compiles) is no part of the crate that ships and is not counted.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::code::kani::find::{Module, parse, targets};
use crate::release::brands::TEST_TREES;

/// The files, lines, `#[test]` attributes and `proptest!` blocks of the Rust sources counted.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub files: usize,
    pub lines: usize,
    pub tests: usize,
    pub proptests: usize,
}

/// What a folder that is walked holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Folder {
    /// A crate: build output and nested fuzz workspaces in it are not its sources.
    Crate,
    /// Part of a test tree. It mirrors source folders and holds neither, so a folder there may be named `target` or `fuzz`.
    Tree,
}

/// The counts of the crate in `dir`, a folder under `root`, and of the root test trees that mirror it.
pub fn crate_counts(root: &Path, dir: &Path) -> Counts {
    let mut folders = vec![(dir.to_path_buf(), Folder::Crate)];
    if let Some(rel) = dir.strip_prefix(root).ok().filter(|rel| !rel.as_os_str().is_empty()) {
        folders.extend(TEST_TREES.iter().map(|tree| (root.join(tree).join(rel), Folder::Tree)));
    }
    counts_of(root, &folders)
}

/// The counts of the Rust sources of `folders`, without the Kani module files.
fn counts_of(root: &Path, folders: &[(PathBuf, Folder)]) -> Counts {
    let mut sources = BTreeMap::new();
    for (folder, holds) in folders {
        read_sources(root, folder, *holds, &mut sources);
    }
    let kani = kani_files(&sources);
    let mut c = Counts::default();
    for (_, text) in sources.iter().filter(|(file, _)| !kani.contains(file.as_str())) {
        c.files += 1;
        c.lines += text.lines().count();
        let (tests, proptests) = count_tests(text);
        c.tests += tests;
        c.proptests += proptests;
    }
    c
}

/// The Rust sources under `dir`, by their path from `root` with `/` separators, but those of dot folders and of the folders `holds` leaves out.
fn read_sources(root: &Path, dir: &Path, holds: Folder, found: &mut BTreeMap<String, String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name();
        let name = name.to_string_lossy();
        // The file type does not follow symlinks, so a link cannot loop the walk.
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_dir() {
            let build_target = name == "target" && p.join("CACHEDIR.TAG").is_file();
            let left_out = holds == Folder::Crate && (build_target || name == "fuzz");
            if !left_out && !name.starts_with('.') {
                read_sources(root, &p, holds, found);
            }
        } else if kind.is_file()
            && name.ends_with(".rs")
            && let Ok(text) = std::fs::read_to_string(&p)
        {
            let parts: Vec<_> = p.strip_prefix(root).unwrap_or(&p).components().map(|c| c.as_os_str().to_string_lossy()).collect();
            found.insert(parts.join("/"), text);
        }
    }
}

/// The files of `sources` that only `cargo kani` compiles: the harness files by their name, those a `#[cfg(kani)]` module loads, and those such a
/// file declares in turn.
fn kani_files(sources: &BTreeMap<String, String>) -> BTreeSet<&str> {
    let harness = sources.keys().map(String::as_str).filter(|f| f.rsplit('/').next() == Some(crate::code::kani::HARNESS_FILE));
    let declared = sources.iter().filter(|(_, text)| text.contains("kani")).flat_map(|(file, _)| loaded(sources, file, |m| m.cfg_kani));
    let mut todo: Vec<&str> = harness.chain(declared).collect();
    let mut kani = BTreeSet::new();
    while let Some(file) = todo.pop() {
        if kani.insert(file) {
            todo.extend(loaded(sources, file, |_| true));
        }
    }
    kani
}

/// The files of `sources` that the modules of `file` that `keep` selects may load.
fn loaded<'a>(sources: &'a BTreeMap<String, String>, file: &str, keep: impl Fn(&Module) -> bool) -> Vec<&'a str> {
    let Some(text) = sources.get(file) else { return Vec::new() };
    parse(text)
        .modules
        .iter()
        .filter(|module| !module.inline && keep(module))
        .filter_map(|module| targets(file, module))
        .flatten()
        .filter_map(|target| sources.get_key_value(&target).map(|(found, _)| found.as_str()))
        .collect()
}

/// The Rust files under `dir` that count as the crate's own, and their lines: nested fuzz workspaces, build output and Kani module files are
/// left out.
pub fn files_and_lines(dir: &Path) -> (usize, usize) {
    let c = counts_of(dir, &[(dir.to_path_buf(), Folder::Crate)]);
    (c.files, c.lines)
}

/// `#[test]` attributes and `proptest!` blocks (each block may hold many
/// property tests, and macro-generated tests are only counted once — use
/// `--exact` for harness-accurate numbers).
pub fn count_tests(src: &str) -> (usize, usize) {
    let mut tests = 0;
    let mut props = 0;
    for line in src.lines() {
        let t = line.trim_start();
        if t.starts_with("//") {
            continue;
        }
        tests += t.matches("#[test]").count();
        if t.starts_with("proptest!") {
            props += 1;
        }
    }
    (tests, props)
}

fn exact_tests(pkg: &str) -> Option<usize> {
    let out = crate::cargo().args(["test", "-q", "-p", pkg, "--", "--list"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.ends_with(": test")).count())
}

pub fn run(root: &Path, exact: bool) -> Result<(), String> {
    let meta = crate::metadata()?;
    let mut rows = Vec::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        let name = p["name"].as_str().unwrap_or("?").to_owned();
        let Some(dir) = p["manifest_path"].as_str().and_then(|m| Path::new(m).parent().map(Path::to_path_buf)) else {
            continue;
        };
        if !dir.starts_with(root) {
            return Err(format!("stats: {} is not under {}, so its test trees cannot be found", dir.display(), root.display()));
        }
        let c = crate_counts(root, &dir);
        let ex = if exact { exact_tests(&name) } else { None };
        rows.push((name, c, ex));
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));

    let exact_col = if exact { format!(" {:>8}", "harness") } else { String::new() };
    println!("{:<26} {:>6} {:>8} {:>7} {:>10}{exact_col}", "crate", "files", "lines", "#[test]", "proptest!");
    println!("{}", "-".repeat(62 + if exact { 9 } else { 0 }));
    let mut total = Counts::default();
    let mut total_exact = 0;
    for (name, c, ex) in &rows {
        let ex_s = match (exact, ex) {
            (false, _) => String::new(),
            (true, Some(n)) => {
                total_exact += n;
                format!(" {n:>8}")
            }
            (true, None) => format!(" {:>8}", "error"),
        };
        println!("{name:<26} {:>6} {:>8} {:>7} {:>10}{ex_s}", c.files, c.lines, c.tests, c.proptests);
        total.files += c.files;
        total.lines += c.lines;
        total.tests += c.tests;
        total.proptests += c.proptests;
    }
    println!("{}", "-".repeat(62 + if exact { 9 } else { 0 }));
    let ex_s = if exact { format!(" {total_exact:>8}") } else { String::new() };
    println!("{:<26} {:>6} {:>8} {:>7} {:>10}{ex_s}", "TOTAL", total.files, total.lines, total.tests, total.proptests);
    if !exact {
        println!("\n(#[test] counts source attributes; macro-generated tests count once. Use --exact for harness counts.)");
    }
    Ok(())
}
