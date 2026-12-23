//! Which crates hold Kani harnesses, found by the module declarations in their sources, and whether every harness file is reached.
//!
//! A **harness file** is a `kani_proofs.rs` under a crate's `src` folder or under `kani-tests/`, or a file that holds a `#[kani::proof]` attribute
//! and is under `kani-tests/` or is named `kani_*.rs`. Exactly one source file declares each, once, under `#[cfg(kani)]`, with `mod` or with
//! `#[path]` and `mod`. Nothing else compiles it, so a file that is not declared proves nothing.
//! A crate **has harnesses** when a source file of it declares a `kani_proofs` module under `#[cfg(kani)]` or holds a `#[kani::proof]` attribute.
//! Only a `.rs` file that holds the word `kani` is read as Rust: each declaration and attribute that matters holds it.

use std::collections::{BTreeMap, BTreeSet};

use super::HARNESS_FILE;
use crate::code::i18n::source::{Token, tokens};
use crate::layout::gate::{self, Gate};
use crate::release::brands::TEST_TREES;

/// The tree the harness files move to.
const KANI_TREE: &str = "kani-tests/";

/// The name of the module a source file declares its harness file with.
const MODULE: &str = "kani_proofs";

/// A crate with harnesses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Harnessed {
    /// Its folder, such as `crates/calc`.
    pub dir: String,
    /// The `#[kani::proof]` attributes in its sources. A macro that writes one makes a harness for each use, so Kani may list more.
    pub proofs: usize,
}

/// A `mod` item of a file.
#[derive(Debug)]
pub(crate) struct Module {
    pub(crate) name: String,
    /// The text of its `#[path]` attribute.
    pub(crate) path: Option<String>,
    /// Whether its body is in braces, so that it names no file.
    pub(crate) inline: bool,
    /// Whether `#[cfg(kani)]` holds it, on itself or on a module around it.
    pub(crate) cfg_kani: bool,
    /// The same for `#[cfg(test)]`.
    pub(crate) cfg_test: bool,
    /// The build that alone compiles it, on itself or on a module around it: a test build or a `cargo kani` one.
    pub(crate) gate: Option<Gate>,
    /// The inline modules it sits in, the outermost first.
    pub(crate) parents: Vec<String>,
}

/// A function under `#[test]`.
#[derive(Debug)]
pub(crate) struct TestFn {
    pub(crate) name: String,
    /// The inline modules it sits in, the outermost first.
    pub(crate) parents: Vec<String>,
}

/// An inline module whose body is open: its name, whether `cfg(kani)` and `cfg(test)` hold in it, and the build that alone compiles it.
struct Open {
    name: String,
    cfg_kani: bool,
    cfg_test: bool,
    gate: Option<Gate>,
}

/// What a file declares.
#[derive(Default)]
pub(crate) struct Source {
    pub(crate) modules: Vec<Module>,
    pub(crate) tests: Vec<TestFn>,
    proofs: usize,
}

/// The crates with harnesses among `files` (repository paths, with `/`), sorted by folder. `read` gives the text of one of them. The error lists
/// every harness file that is not reached as it should be, every declaration that is wrong and every file that cannot be read.
pub fn find_harnesses(files: &[String], read: impl Fn(&str) -> Result<String, String>) -> Result<Vec<Harnessed>, String> {
    let mut problems = Vec::new();
    let sources = read_sources(files, &read, &mut problems);
    let harness_files = harness_files(files, &sources);
    let declared = declarations(files, &sources, &harness_files, &mut problems);
    check_each_once(&harness_files, &declared, &mut problems);
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    Ok(crates_of(&sources, &declared))
}

/// The crate whose sources hold `file`: the folder above its first `src` folder.
fn crate_of(file: &str) -> Option<&str> {
    // A file of the root test trees is part of no crate's sources.
    if TEST_TREES.iter().any(|tree| file.starts_with(tree)) {
        return None;
    }
    file.split_once("/src/").map(|(dir, _)| dir)
}

/// What each `.rs` file of a crate or of `kani-tests/` declares, for those that hold the word `kani`.
fn read_sources<'a>(files: &'a [String], read: &impl Fn(&str) -> Result<String, String>, problems: &mut Vec<String>) -> BTreeMap<&'a str, Source> {
    let mut sources = BTreeMap::new();
    let held = files.iter().map(String::as_str).filter(|f| f.ends_with(".rs") && (crate_of(f).is_some() || f.starts_with(KANI_TREE)));
    for file in held {
        match read(file) {
            Ok(text) if text.contains("kani") => {
                sources.insert(file, parse(&text));
            }
            Ok(_) => {}
            Err(problem) => problems.push(problem),
        }
    }
    sources
}

/// The harness files among `files` (see the module's own description).
fn harness_files<'a>(files: &'a [String], sources: &BTreeMap<&str, Source>) -> BTreeSet<&'a str> {
    let is_one = |file: &str| {
        let tree = file.starts_with(KANI_TREE);
        if !file.ends_with(".rs") || !(tree || crate_of(file).is_some()) {
            return false;
        }
        let name = file.rsplit('/').next().unwrap_or(file);
        name == HARNESS_FILE || ((tree || name.starts_with("kani_")) && sources.get(file).is_some_and(|s| s.proofs > 0))
    };
    files.iter().map(String::as_str).filter(|f| is_one(f)).collect()
}

/// The source files that declare each harness file, a file once for each of its declarations. A declaration that is about harnesses (a module named
/// `kani_*`, or one whose file is a harness file or lies under `kani-tests/`) is also checked for its `#[cfg(kani)]` and its file.
fn declarations<'a>(
    files: &[String],
    sources: &BTreeMap<&'a str, Source>,
    harness_files: &BTreeSet<&str>,
    problems: &mut Vec<String>,
) -> BTreeMap<String, Vec<&'a str>> {
    let present: BTreeSet<&str> = files.iter().map(String::as_str).collect();
    let mut declared: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (file, source) in sources.iter().filter(|(file, _)| crate_of(file).is_some()) {
        for module in &source.modules {
            let named = module.name.starts_with("kani_");
            let Some(targets) = targets(file, module) else {
                if named {
                    problems.push(format!("{file}: the `#[path]` of `mod {}` leaves the repository or is not a plain relative path", module.name));
                }
                continue;
            };
            let found = targets.iter().find(|t| present.contains(t.as_str()));
            let harness = found.is_some_and(|t| harness_files.contains(t.as_str()));
            let at_a_harness_place = |t: &String| t.starts_with(KANI_TREE) || t.ends_with(&format!("/{HARNESS_FILE}"));
            if !(named || harness || targets.iter().any(at_a_harness_place)) {
                continue;
            }
            if !module.cfg_kani {
                problems.push(format!(
                    "{file}: `mod {}` is not under `#[cfg(kani)]`: an ordinary build would compile the harnesses and fail on `kani`",
                    module.name
                ));
            }
            match found {
                _ if module.inline => {}
                Some(target) if harness => declared.entry(target.clone()).or_default().push(file),
                Some(_) => {}
                None => {
                    problems.push(format!("{file}: `mod {};` names {}, which is not a file of the repository", module.name, targets.join(" or ")))
                }
            }
        }
    }
    declared
}

/// Every harness file must be declared exactly once.
fn check_each_once(harness_files: &BTreeSet<&str>, declared: &BTreeMap<String, Vec<&str>>, problems: &mut Vec<String>) {
    for file in harness_files {
        match declared.get(*file).map(Vec::as_slice) {
            Some([_]) => {}
            Some(by) => problems.push(format!("{file}: declared {} times ({}): one source file must declare it once", by.len(), by.join(", "))),
            None => problems.push(format!(
                "{file}: no source file declares it, so nothing compiles its harnesses: add `#[cfg(kani)]` and `mod {MODULE};` to its source file \
                 (with `#[path]` when the file is under {KANI_TREE})"
            )),
        }
    }
}

/// The crates that declare a harness module or hold an attribute, with their attributes: those of a file under `kani-tests/` count for the crate
/// that declares it.
fn crates_of(sources: &BTreeMap<&str, Source>, declared: &BTreeMap<String, Vec<&str>>) -> Vec<Harnessed> {
    let mut found: BTreeMap<&str, usize> = BTreeMap::new();
    for (file, source) in sources {
        let declares = source.modules.iter().any(|m| m.name == MODULE && m.cfg_kani);
        if let Some(dir) = crate_of(file).filter(|_| declares || source.proofs > 0) {
            *found.entry(dir).or_default() += source.proofs;
        }
    }
    for (file, by) in declared.iter().filter(|(file, _)| file.starts_with(KANI_TREE)) {
        if let Some(dir) = by.first().and_then(|declarer| crate_of(declarer)) {
            *found.entry(dir).or_default() += sources.get(file.as_str()).map_or(0, |source| source.proofs);
        }
    }
    found.into_iter().map(|(dir, proofs)| Harnessed { dir: dir.to_owned(), proofs }).collect()
}

/// The files the module `module` of `file` may be: the one its `#[path]` names, else `name.rs` and `name/mod.rs`, as rustc looks for them. `None`
/// when the path is not a relative one inside the repository.
pub(crate) fn targets(file: &str, module: &Module) -> Option<Vec<String>> {
    let (folder, name) = file.rsplit_once('/').unwrap_or(("", file));
    let root = matches!(name, "lib.rs" | "main.rs" | "mod.rs") || folder.ends_with("/src/bin");
    targets_from(file, module, root)
}

/// As [`targets`], where `beside` says that `file` keeps its modules beside it, as a crate root, a `mod.rs` and a file loaded by `#[path]` do.
pub(crate) fn targets_from(file: &str, module: &Module, beside: bool) -> Option<Vec<String>> {
    let (folder, name) = file.rsplit_once('/').unwrap_or(("", file));
    let stem = name.strip_suffix(".rs").unwrap_or(name);
    // A file that is not beside its modules keeps them in the folder of its name, and an inline module's under both.
    let mut below = if beside { folder.to_owned() } else { join(folder, stem) };
    for parent in &module.parents {
        below = join(&below, parent);
    }
    match &module.path {
        // A `#[path]` outside every inline module is relative to the folder of the file.
        Some(path) => Some(vec![resolve(if module.parents.is_empty() { folder } else { &below }, path)?]),
        None => {
            let at = join(&below, &module.name);
            Some(vec![format!("{at}.rs"), format!("{at}/mod.rs")])
        }
    }
}

/// `rest` in the folder `folder`, which may be the root (`""`).
fn join(folder: &str, rest: &str) -> String {
    if folder.is_empty() { rest.to_owned() } else { format!("{folder}/{rest}") }
}

/// `path` from the folder `folder`, with `.` and `..` worked out: `None` when it is absolute, holds a `\` or a drive, or climbs above the root.
fn resolve(folder: &str, path: &str) -> Option<String> {
    if path.starts_with('/') || path.contains(['\\', ':']) {
        return None;
    }
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

/// The `mod` items of a text with their attributes, its `#[test]` functions and its `#[kani::proof]` attributes, comments and literals aside.
pub(crate) fn parse(text: &str) -> Source {
    let (tokens, _) = tokens(text);
    let mut source = Source::default();
    // The braces open here: for the body of an inline module, what holds in it.
    let mut open: Vec<Option<Open>> = Vec::new();
    let mut attributes: Vec<&[Token]> = Vec::new();
    let mut at = 0;
    while let Some(token) = tokens.get(at) {
        match token {
            Token::Punct('#') => {
                if let Some((body, next, inner)) = attribute(&tokens, at) {
                    source.proofs += usize::from(is_proof(body));
                    if !inner {
                        attributes.push(body);
                    }
                    at = next;
                    continue;
                }
                attributes.clear();
            }
            // A visibility stands between the attributes and the item, so it keeps them.
            Token::Ident(word) if word == "pub" => {
                at = after_visibility(&tokens, at);
                continue;
            }
            Token::Ident(word) if word == "mod" => {
                let declared = module(&tokens, at, &attributes, &open);
                attributes.clear();
                if let Some(declared) = declared {
                    if declared.inline {
                        open.push(Some(Open {
                            name: declared.name.clone(),
                            cfg_kani: declared.cfg_kani,
                            cfg_test: declared.cfg_test,
                            gate: declared.gate,
                        }));
                    }
                    source.modules.push(declared);
                    at += 3;
                    continue;
                }
            }
            Token::Ident(word) if word == "fn" => {
                let tested = attributes.iter().any(|body| matches!(body, [Token::Ident(test)] if test == "test"));
                if let Some(Token::Ident(name)) = tokens.get(at + 1).filter(|_| tested) {
                    source.tests.push(TestFn { name: name.clone(), parents: open.iter().flatten().map(|o| o.name.clone()).collect() });
                }
                attributes.clear();
            }
            Token::Punct('{') => {
                open.push(None);
                attributes.clear();
            }
            Token::Punct('}') => {
                open.pop();
                attributes.clear();
            }
            _ => attributes.clear(),
        }
        at += 1;
    }
    source
}

/// The attribute that starts at the `#` at `at`: the tokens between its brackets, the place after it and whether it is an inner one (`#!`).
fn attribute(tokens: &[Token], at: usize) -> Option<(&[Token], usize, bool)> {
    let inner = tokens.get(at + 1) == Some(&Token::Punct('!'));
    let open = at + 1 + usize::from(inner);
    if tokens.get(open) != Some(&Token::Punct('[')) {
        return None;
    }
    let mut depth = 0usize;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        match token {
            Token::Punct('[') => depth += 1,
            Token::Punct(']') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some((tokens.get(open + 1..i)?, i + 1, inner));
                }
            }
            _ => {}
        }
    }
    Some((tokens.get(open + 1..)?, tokens.len(), inner))
}

/// The place after `pub`, or after `pub(crate)` and the like, at `at`.
fn after_visibility(tokens: &[Token], at: usize) -> usize {
    if tokens.get(at + 1) != Some(&Token::Punct('(')) {
        return at + 1;
    }
    tokens.iter().enumerate().skip(at + 1).find(|(_, t)| **t == Token::Punct(')')).map_or(tokens.len(), |(i, _)| i + 1)
}

/// The module declared at the `mod` at `at`: `mod name;` or `mod name {`, under `attributes` in the braces `open`.
fn module(tokens: &[Token], at: usize, attributes: &[&[Token]], open: &[Option<Open>]) -> Option<Module> {
    let (Some(Token::Ident(name)), Some(Token::Punct(end @ (';' | '{')))) = (tokens.get(at + 1), tokens.get(at + 2)) else { return None };
    let around = open.iter().flatten();
    Some(Module {
        name: name.clone(),
        path: attributes.iter().find_map(|body| path_of(body)),
        inline: *end == '{',
        cfg_kani: attributes.iter().any(|body| is_cfg(body, "kani")) || around.clone().any(|m| m.cfg_kani),
        cfg_test: attributes.iter().any(|body| is_cfg(body, "test")) || around.clone().any(|m| m.cfg_test),
        gate: attributes.iter().map(|body| gate::of(body)).chain(around.clone().map(|m| m.gate)).fold(None, gate::stronger),
        parents: around.map(|m| m.name.clone()).collect(),
    })
}

/// Whether an attribute's tokens are `cfg(<name>)`.
fn is_cfg(body: &[Token], name: &str) -> bool {
    matches!(body, [Token::Ident(cfg), Token::Punct('('), Token::Ident(word), Token::Punct(')')] if cfg == "cfg" && word == name)
}

/// The text of a `path = "…"` attribute.
fn path_of(body: &[Token]) -> Option<String> {
    match body {
        [Token::Ident(word), Token::Punct('='), Token::Text { text, .. }] if word == "path" => Some(text.clone()),
        _ => None,
    }
}

/// Whether an attribute marks a harness: `kani::proof`, `kani::proof_for_contract(…)`, or either inside `cfg_attr`.
fn is_proof(body: &[Token]) -> bool {
    matches!(body.first(), Some(Token::Ident(first)) if first == "kani" || first == "cfg_attr")
        && body.windows(4).any(|w| {
            matches!(w, [Token::Ident(kani), Token::Punct(':'), Token::Punct(':'), Token::Ident(proof)]
                if kani == "kani" && (proof == "proof" || proof == "proof_for_contract"))
        })
}

/// What `cargo xtask kani --list` prints: each crate with harnesses and its attributes, and the total.
pub fn listing(found: &[Harnessed]) -> String {
    let total = found.iter().fold(0usize, |sum, one| sum.saturating_add(one.proofs));
    let mut text: String = found.iter().map(|one| format!("{}: {}\n", one.dir, one.proofs)).collect();
    text.push_str(&format!(
        "kani: {total} `#[kani::proof]` attributes in {} crates (a macro that writes one makes a harness for each use, so Kani may list more)",
        found.len()
    ));
    text
}

/// What `cargo xtask kani --list --markdown` prints: a Markdown table with a row for each crate, sorted by crate name, and the total.
pub fn markdown_table(found: &[Harnessed]) -> String {
    let mut sorted: Vec<&Harnessed> = found.iter().collect();
    sorted.sort_by(|a, b| a.dir.cmp(&b.dir));
    let total = found.iter().fold(0usize, |sum, one| sum.saturating_add(one.proofs));
    let mut text = String::from("| Crate | Harnesses |\n| --- | ---: |\n");
    for one in sorted {
        text.push_str(&format!("| {} | {} |\n", one.dir, one.proofs));
    }
    text.push_str(&format!("| **Total** | **{total}** |"));
    text
}
