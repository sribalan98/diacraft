//! The check for the filters of `.config/nextest.toml`: every `test(...)` and `package(...)` term matches a test of the tree, so that a test that moves
//! takes its filter with it. It reads the sources and builds nothing. It reads `|`, `&`, parentheses, `test(=name)`, `package(name)` and
//! `test(/name/)` with `^` before the name, `$` after it, both or neither; any other expression fails the check, so that none passes unread.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::code::kani::find::parse;
use crate::layout::checks::Mode;
use crate::layout::items::MOST_BYTES;
use crate::layout::repo::Repo;

/// The configuration, from the root.
const CONFIG: &str = ".config/nextest.toml";

/// The most modules in one another that the walk of a crate follows.
const DEEPEST_MODULE: usize = 32;

/// The most parentheses in one another that a filter may hold.
const DEEPEST_GROUP: usize = 32;

/// A filter, as far as the check reads one. A term keeps the words it is written in.
enum Filter {
    Named { term: String, name: String },
    Part { term: String, part: String, from_start: bool, to_end: bool },
    Package { term: String, name: String },
    All(Vec<Filter>),
    Any(Vec<Filter>),
}

/// The tests of each package, by the names nextest gives them.
type Names = BTreeMap<String, BTreeSet<String>>;

/// The terms of the filters under `root` that match no test of `repo`, each as a line for a person. A configuration that cannot be read, and a filter
/// that the check cannot read, is an error. A tree that has no configuration, as the public one, has no term to match.
pub(crate) fn check(root: &Path, repo: &Repo) -> Result<Vec<String>, String> {
    let config = root.join(CONFIG);
    if matches!(config.try_exists(), Ok(false)) {
        return Ok(Vec::new());
    }
    let text = read(&config)?;
    let names = names(root, repo)?;
    let mut unmatched = Vec::new();
    for expression in expressions(&text)? {
        let filter = filter(&expression).map_err(|unread| {
            let start = unread.lines().next().unwrap_or_default().trim();
            format!("{CONFIG}:{}: cannot read the filter from `{start}`", line_of(&text, start))
        })?;
        judge(&filter, &names, None, &mut |term| {
            unmatched.push(format!("{CONFIG}:{}: `{term}` matches no test of the tree", line_of(&text, term)));
        });
    }
    Ok(unmatched)
}

/// Why a run in `mode` fails on `unmatched`, if it does: `--deny` does on any of them.
pub(crate) fn refusal(mode: Mode, unmatched: &[String]) -> Result<(), String> {
    if mode != Mode::Deny || unmatched.is_empty() {
        return Ok(());
    }
    Err(format!("layout: {} terms of {CONFIG} match no test:\n{}", unmatched.len(), unmatched.join("\n")))
}

/// The text of `file`, which must be no larger than the checks read.
fn read(file: &Path) -> Result<String, String> {
    let name = file.display();
    let size = std::fs::metadata(file).map_err(|e| format!("{name}: cannot read: {e}"))?.len();
    if size > MOST_BYTES as u64 {
        return Err(format!("{name}: is {size} bytes, more than the checks read"));
    }
    std::fs::read_to_string(file).map_err(|e| format!("{name}: cannot read: {e}"))
}

/// The filter expressions of every profile: its `default-filter` and the `filter` of each of its overrides.
fn expressions(text: &str) -> Result<Vec<String>, String> {
    let table: toml::Table = text.parse().map_err(|e| format!("{CONFIG}: cannot read: {e}"))?;
    let mut found = Vec::new();
    for profile in table.get("profile").and_then(toml::Value::as_table).into_iter().flat_map(|profiles| profiles.values()) {
        let overrides = profile.get("overrides").and_then(toml::Value::as_array);
        let of_overrides = overrides.into_iter().flatten().filter_map(|one| one.get("filter"));
        found.extend(profile.get("default-filter").into_iter().chain(of_overrides).filter_map(toml::Value::as_str).map(str::to_owned));
    }
    Ok(found)
}

/// The line (from 1) of the first line of `text` that is no comment and holds `words`, else the first line.
fn line_of(text: &str, words: &str) -> usize {
    text.lines().position(|line| !line.trim_start().starts_with('#') && line.contains(words)).map_or(1, |at| at + 1)
}

/// The filter of `expression`. The error is the expression from the place that could not be read.
fn filter(expression: &str) -> Result<Filter, String> {
    let (filter, rest) = any(expression, 0)?;
    let rest = rest.trim_start();
    if rest.is_empty() { Ok(filter) } else { Err(rest.to_owned()) }
}

/// The union at the head of `text`, and what follows it.
fn any(text: &str, depth: usize) -> Result<(Filter, &str), String> {
    let (first, mut rest) = all(text, depth)?;
    let mut parts = vec![first];
    while let Some(after) = rest.trim_start().strip_prefix('|') {
        let (part, after) = all(after, depth)?;
        parts.push(part);
        rest = after;
    }
    Ok((Filter::Any(parts), rest))
}

/// The intersection at the head of `text`, and what follows it.
fn all(text: &str, depth: usize) -> Result<(Filter, &str), String> {
    let (first, mut rest) = term(text, depth)?;
    let mut parts = vec![first];
    while let Some(after) = rest.trim_start().strip_prefix('&') {
        let (part, after) = term(after, depth)?;
        parts.push(part);
        rest = after;
    }
    Ok((Filter::All(parts), rest))
}

/// The term or the filter in parentheses at the head of `text`, and what follows it.
fn term(text: &str, depth: usize) -> Result<(Filter, &str), String> {
    let text = text.trim_start();
    let unread = || text.to_owned();
    if let Some(inner) = text.strip_prefix('(') {
        if depth >= DEEPEST_GROUP {
            return Err(unread());
        }
        let (filter, rest) = any(inner, depth + 1)?;
        return Ok((filter, rest.trim_start().strip_prefix(')').ok_or_else(unread)?));
    }
    let (predicate, after) = text.split_once('(').ok_or_else(unread)?;
    let (argument, rest) = after.split_once(')').ok_or_else(unread)?;
    let written = text.get(..text.len() - rest.len()).unwrap_or(text).to_owned();
    let found = match predicate {
        "package" if is_word(argument, &['_', '-']) => Filter::Package { term: written, name: argument.to_owned() },
        "test" => test(written, argument).ok_or_else(unread)?,
        _ => return Err(unread()),
    };
    Ok((found, rest))
}

/// The `test(...)` term written `term`, of `argument`: `=name` or `/expression/`.
fn test(term: String, argument: &str) -> Option<Filter> {
    if let Some(name) = argument.strip_prefix('=') {
        return is_word(name, &['_', ':']).then(|| Filter::Named { term, name: name.to_owned() });
    }
    let expression = argument.strip_prefix('/')?.strip_suffix('/')?;
    let (expression, from_start) = expression.strip_prefix('^').map_or((expression, false), |rest| (rest, true));
    let (part, to_end) = expression.strip_suffix('$').map_or((expression, false), |rest| (rest, true));
    is_word(part, &['_', ':']).then(|| Filter::Part { term, part: part.to_owned(), from_start, to_end })
}

/// Whether `text` is letters, digits and `others` alone, and not empty.
fn is_word(text: &str, others: &[char]) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || others.contains(&c))
}

/// Calls `unmatched` with each term of `filter` that matches no test of `names` in the packages of `scope` (`None`: of any package).
fn judge<'f>(filter: &'f Filter, names: &Names, scope: Option<&BTreeSet<&'f str>>, unmatched: &mut impl FnMut(&'f str)) {
    let tests = || names.iter().filter(|(package, _)| scope.is_none_or(|packages| packages.contains(package.as_str()))).flat_map(|(_, tests)| tests);
    match filter {
        Filter::Package { term, name } => {
            if names.get(name).is_none_or(BTreeSet::is_empty) {
                unmatched(term);
            }
        }
        Filter::Named { term, name } => {
            if !tests().any(|test| test == name) {
                unmatched(term);
            }
        }
        Filter::Part { term, part, from_start, to_end } => {
            if !tests().any(|test| holds(test, part, *from_start, *to_end)) {
                unmatched(term);
            }
        }
        Filter::All(parts) => {
            let narrowed = match (packages(filter), scope) {
                (Some(own), Some(outer)) => Some(&own & outer),
                (own, outer) => own.or_else(|| outer.cloned()),
            };
            for part in parts {
                judge(part, names, narrowed.as_ref(), unmatched);
            }
        }
        Filter::Any(parts) => {
            for part in parts {
                judge(part, names, scope, unmatched);
            }
        }
    }
}

/// The packages that the tests of `filter` are in, `None` for any package.
fn packages(filter: &Filter) -> Option<BTreeSet<&str>> {
    match filter {
        Filter::Package { name, .. } => Some(BTreeSet::from([name.as_str()])),
        Filter::Named { .. } | Filter::Part { .. } => None,
        Filter::All(parts) => parts.iter().filter_map(packages).reduce(|one, other| &one & &other),
        Filter::Any(parts) => parts.iter().map(packages).collect::<Option<Vec<_>>>().map(|sets| sets.into_iter().flatten().collect()),
    }
}

/// Whether the name of a test holds `part`, at its start, at its end, both or anywhere.
fn holds(name: &str, part: &str, from_start: bool, to_end: bool) -> bool {
    match (from_start, to_end) {
        (true, true) => name == part,
        (true, false) => name.starts_with(part),
        (false, true) => name.ends_with(part),
        (false, false) => name.contains(part),
    }
}

/// The tests of each package: those of its library, its binaries and its integration tests.
fn names(root: &Path, repo: &Repo) -> Result<Names, String> {
    let mut names = Names::new();
    for folder in &repo.crates {
        let manifest = format!("{folder}/Cargo.toml");
        let package = package_of(&read(&root.join(&manifest))?).ok_or_else(|| format!("{manifest}: names no package"))?;
        let tests = names.entry(package).or_default();
        let binary = format!("{folder}/src/bin/");
        let binaries = repo.sources.keys().filter(|path| path.starts_with(&binary));
        let roots = [format!("{folder}/src/lib.rs"), format!("{folder}/src/main.rs"), format!("integration-tests/{folder}/it/main.rs")];
        for entry in roots.iter().chain(binaries) {
            walk(repo, entry, tests);
        }
    }
    Ok(names)
}

/// The name of the package of the manifest `text`.
fn package_of(text: &str) -> Option<String> {
    text.parse::<toml::Table>().ok()?.get("package")?.get("name")?.as_str().map(str::to_owned)
}

/// Puts into `tests` the names of the tests of the crate root `entry` and of every module it loads.
fn walk(repo: &Repo, entry: &str, tests: &mut BTreeSet<String>) {
    let Some((entry, _)) = repo.sources.get_key_value(entry) else { return };
    let mut todo: Vec<(&str, Vec<String>, bool)> = vec![(entry, Vec::new(), true)];
    while let Some((file, above, beside)) = todo.pop() {
        let Some(source) = repo.sources.get(file) else { continue };
        for test in parse(&source.text).tests {
            let path: Vec<&str> = above.iter().chain(&test.parents).chain([&test.name]).map(String::as_str).collect();
            tests.insert(path.join("::"));
        }
        for (module, target, by_path) in repo.loaded(file, beside) {
            let below: Vec<String> = above.iter().chain(&module.parents).chain([&module.name]).cloned().collect();
            if below.len() <= DEEPEST_MODULE {
                todo.push((target, below, by_path || Repo::is_root(target)));
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/nextest/tests.rs"]
mod tests;
