//! The check for the lines that declare the test and proof modules of a logic file: each names the file's mirror path and comes last.

use crate::code::kani::find::Module;
use crate::layout::gate::Gate;
use crate::layout::items::{Item, Kind as ItemKind, scan_lenient};
use crate::layout::ratchet::{Check, Finding};
use crate::layout::repo::{Kind, Repo, Source, relative_to};

/// Where the module `module` of `path` belongs, or why it has no place. A test or Kani module of any name sits in the file's mirror
/// folder under its own name (`tests.rs`, `kani_proofs.rs`, `fault.rs`); only a crate root (`lib.rs`, `main.rs`) declares
/// `test_support`, which sits in the crate's own folder of the tree.
fn expected(path: &str, module: &Module) -> Result<String, String> {
    let stem = path.strip_suffix(".rs").unwrap_or(path);
    let name = module.name.as_str();
    match module.gate {
        Some(Gate::Kani) => Ok(format!("kani-tests/{stem}/{name}.rs")),
        _ if name == "test_support" => match path.rsplit_once("/src/") {
            Some((folder, "lib.rs" | "main.rs")) => Ok(format!("unit-tests/{folder}/test_support.rs")),
            _ => Err("declares `test_support`, which only the crate root (`lib.rs` or `main.rs`) declares".to_owned()),
        },
        _ => Ok(format!("unit-tests/{stem}/{name}.rs")),
    }
}

/// Why the line that declares `module` in `path` is not the mirror one, when it is not.
fn wrong(repo: &Repo, path: &str, module: &Module) -> Option<String> {
    if !module.parents.is_empty() {
        return Some(format!("declares `{}` inside an inline module; the declarations are the last lines of the file", module.name));
    }
    let target = match expected(path, module) {
        Ok(target) => target,
        Err(why) => return Some(why),
    };
    let wanted = relative_to(path, &target);
    match &module.path {
        Some(named) if *named == wanted && repo.files.contains(&target) => None,
        Some(named) if *named == wanted => Some(format!("`mod {};` names {target}, which is not a file", module.name)),
        _ => Some(format!("`mod {};` must be declared with `#[path = \"{wanted}\"]`", module.name)),
    }
}

/// Whether `item` is a test or proof module: the only items after the first declaration.
fn is_test_module(item: &Item) -> bool {
    item.kind == ItemKind::TestMod || (item.kind == ItemKind::InlineMod && item.test)
}

/// Why the declarations of `names` in `source` are not the last lines of the file, when they are not.
fn not_last(source: &Source, names: &[&str]) -> Option<String> {
    let scan = match scan_lenient(&source.text) {
        Ok(scan) => scan,
        Err(refusal) => return Some(format!("cannot read the items to see where the declarations are: {refusal}")),
    };
    let declaration = |item: &Item| item.kind == ItemKind::TestMod && names.contains(&item.name.as_str());
    let after = scan.items.iter().skip_while(|item| !declaration(item)).find(|item| !is_test_module(item))?;
    Some(format!("the declarations are not last: a {} at line {} follows them", after.kind.word(), after.line))
}

/// The findings in one logic file.
fn file(repo: &Repo, path: &str, source: &Source) -> Vec<String> {
    let declared: Vec<&Module> = source.modules.iter().filter(|m| m.gate.is_some() && !m.inline).collect();
    let mut found: Vec<String> = declared.iter().filter_map(|module| wrong(repo, path, module)).collect();
    if !declared.is_empty() {
        let names: Vec<&str> = declared.iter().map(|m| m.name.as_str()).collect();
        found.extend(not_last(source, &names));
    }
    found
}

pub(crate) fn check(repo: &Repo) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (path, source) in repo.sources.iter().filter(|(_, s)| s.kind == Kind::Logic) {
        let what = file(repo, path, source);
        if !what.is_empty() {
            findings.push(Finding { check: Check::Declarations, path: path.clone(), count: what.len(), what: what.join(", ") });
        }
    }
    findings
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/declarations/tests.rs"]
mod tests;
