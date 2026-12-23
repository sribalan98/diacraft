//! The list of the window's words that are translated, and the check that the ribbon's words go through the lookup.
//!
//! `cargo xtask i18n extract` writes [`LIST`] from the lookup and marker macros of `crates/ui-egui/src` ([`extract`]).
//! `cargo xtask i18n` fails when the list is stale, or when a word of the ribbon or of Options, Language is written outside a macro
//! ([`lint`]). `cargo xtask i18n report` says what each language's catalog lacks of the list ([`report`]). The translation tasks work
//! from the list.

pub mod extract;
pub mod lint;
pub mod report;
pub mod source;

use std::path::{Path, PathBuf};

/// The list of the words, a row for each: context, English, places, note.
pub const LIST: &str = "i18n/app/source.tsv";

/// The lines of code whose literals the lint lets pass: `path :: whole line`.
pub const ALLOW: &str = "i18n/app/lint-allow.txt";

/// The folder of the catalogs, one folder for each language's code.
pub const LOCALES: &str = "i18n/app/locales";

/// The name of a language's catalog in its folder.
pub const CATALOG: &str = "diacraft.tsv";

/// The folder whose macros the list is made from.
const SOURCES: &str = "crates/ui-egui/src";

/// The most source files read, so that a strange tree cannot make the walk run without end.
const MOST_FILES: usize = 4_000;

/// `cargo xtask i18n [extract|check|report]`.
pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    match args {
        ["extract"] => write_list(root),
        [] | ["check"] => check(root),
        ["report"] => print_report(root),
        other => Err(format!(
            "unknown arguments `{}`: `extract` writes {LIST}, `check` (the default) verifies it and the source, `report` says what each catalog lacks",
            other.join(" ")
        )),
    }
}

/// Writes [`LIST`] from the source as it is.
fn write_list(root: &Path) -> Result<(), String> {
    let rows = extract::rows(&read_sources(root)?)?;
    let path = root.join(LIST);
    std::fs::write(&path, extract::table(&rows)).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("i18n: {} rows in {LIST}", rows.len());
    Ok(())
}

/// Prints what each offered language's catalog lacks of the list the source makes, and what it holds that the list has not. It fails only when a file cannot be read.
fn print_report(root: &Path) -> Result<(), String> {
    let rows = extract::rows(&read_sources(root)?)?;
    print!("{}", report::text(&report::shares(root, &rows)?, rows.len()));
    Ok(())
}

/// Fails when [`LIST`] is not what the source makes, or when the lint finds a word outside the lookups.
pub fn check(root: &Path) -> Result<(), String> {
    let mut problems = Vec::new();
    let files = read_sources(root)?;
    let rows = extract::rows(&files)?;
    let held = std::fs::read_to_string(root.join(LIST)).map_err(|e| format!("{LIST}: {e}"))?;
    if held != extract::table(&rows) {
        problems.push(format!("{LIST} is not what the source makes: run `cargo xtask i18n extract` and commit it"));
    }
    let allow = std::fs::read_to_string(root.join(ALLOW)).map_err(|e| format!("{ALLOW}: {e}"))?;
    problems.extend(lint::problems(&files, &allow));
    if problems.is_empty() {
        println!("i18n: ok ({} rows)", rows.len());
        return Ok(());
    }
    Err(format!("i18n:\n  {}", problems.join("\n  ")))
}

/// Every Rust source of [`SOURCES`] that is not test code: its path from the root, and its text. Sorted by path.
pub fn read_sources(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut folders = vec![root.join(SOURCES)];
    while let Some(folder) = folders.pop() {
        let entries = std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for entry in entries {
            let path = entry.map_err(|e| format!("{}: {e}", folder.display()))?.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                found.push(path);
            }
            if found.len() + folders.len() > MOST_FILES {
                return Err(format!("{SOURCES} holds more than {MOST_FILES} files and folders"));
            }
        }
    }
    let mut sources = Vec::with_capacity(found.len());
    for path in found {
        let relative = path.strip_prefix(root).map_err(|_| format!("{} is outside the repository", path.display()))?;
        let relative = relative.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
        if crate::release::brands::is_test_path(&relative) {
            continue;
        }
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{relative}: {e}"))?;
        sources.push((relative, text));
    }
    sources.sort();
    Ok(without_test_modules(sources))
}

/// `sources` without the files of the modules they declare behind `#[cfg(test)]` or `#[cfg(kani)]`.
fn without_test_modules(sources: Vec<(String, String)>) -> Vec<(String, String)> {
    let held: Vec<String> =
        sources.iter().flat_map(|(path, text)| source::test_modules(path, text).into_iter().map(|module| module_stem(&module.file))).collect();
    sources
        .into_iter()
        .filter(|(path, _)| !held.iter().any(|at| path.strip_prefix(at.as_str()).is_some_and(|rest| rest == ".rs" || rest.starts_with('/'))))
        .collect()
}

/// The place of the module in the file at `file`: the file without its extension, or the folder of a `mod.rs`.
fn module_stem(file: &str) -> String {
    file.strip_suffix("/mod.rs").or_else(|| file.strip_suffix(".rs")).unwrap_or(file).to_owned()
}
