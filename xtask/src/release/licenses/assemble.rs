//! Turning what cargo says (which crates each program is built from, on each platform) and what is on disk (each crate's licence files) into the entries and
//! texts of the notices, and into the list of problems the check fails on. No command is run here, so the tests can feed it a made-up registry.

mod allowed;
mod builder;
mod inputs;
mod kept;

pub use allowed::Allowed;
pub use builder::STANDARD;
pub use inputs::Inputs;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use builder::Builder;

/// One package of the lock, as `cargo metadata` describes it.
#[derive(Debug, Clone)]
pub struct Package {
    pub name: String,
    pub version: String,
    /// The licence expression of its manifest.
    pub license: Option<String>,
    pub authors: Vec<String>,
    pub repository: Option<String>,
    /// `registry+...` or `git+...`; none for a crate of this workspace or another one on a path.
    pub source: Option<String>,
    /// The folder of its manifest.
    pub dir: PathBuf,
    /// Part of this workspace: DiaCraft's own, under its own licence.
    pub own: bool,
    /// It has a build dependency on `cc` or `cmake`: it compiles C or C++.
    pub native: bool,
}

/// The crates one platform's programs are built from.
#[derive(Debug, Clone)]
pub struct Build {
    pub triple: String,
    pub label: String,
    /// For each program, its crates as (name, version).
    pub programs: Vec<(String, BTreeSet<(String, String)>)>,
    /// The crates of all the programs built together, which is what `cargo build -p a -p b` compiles.
    pub together: BTreeSet<(String, String)>,
}

/// A crate in the notices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub version: String,
    pub expression: String,
    /// The licences DiaCraft uses it under.
    pub chosen: Vec<String>,
    pub link: String,
    pub notes: Vec<String>,
    /// The texts it is listed with, by their place in [`Assembly::texts`].
    pub texts: Vec<usize>,
    /// For each program, the platforms (places in [`Inputs::builds`]) whose build has the crate.
    pub used_in: Vec<(String, Vec<usize>)>,
}

/// A licence or notice text, once, with the crates that carry it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub title: String,
    pub body: String,
    /// The crates, as `name version`.
    pub users: BTreeSet<String>,
    /// The files it was read from (by their names in the crates), or [`STANDARD`] when no file was.
    pub files: BTreeSet<String>,
}

/// The result: what the file says, and what is wrong.
#[derive(Debug, Clone, Default)]
pub struct Assembly {
    pub entries: Vec<Entry>,
    pub texts: Vec<Text>,
    /// DiaCraft's own crates in the build, which have no entry (their licence is DiaCraft's).
    pub own: Vec<String>,
    /// What the check fails on.
    pub problems: Vec<String>,
    /// What is worth a look and does not fail the check.
    pub warnings: Vec<String>,
}

/// Builds the entries and the texts, and checks the lists of `policy.rs` against them.
pub fn assemble(inputs: &Inputs) -> Assembly {
    assemble_with(inputs, true)
}

/// Builds the entries and the texts. With `check_lists` false, an entry of a list of `policy.rs` that matches nothing here is not called stale: the file this
/// is for covers only some of the builds, and the entry may belong to another (a crate that compiles C code into the desktop programs only). A crate that
/// compiles C code and is not named in `NATIVE_CODE` is a problem either way.
pub fn assemble_with(inputs: &Inputs, check_lists: bool) -> Assembly {
    let mut b = Builder { inputs, out: Assembly::default(), keys: BTreeMap::new(), policy_used: BTreeSet::new() };
    let needed: BTreeSet<&(String, String)> = inputs.builds.iter().flat_map(|build| build.together.iter()).collect();
    let known: BTreeSet<(&str, &str)> = inputs.packages.iter().map(|p| (p.name.as_str(), p.version.as_str())).collect();
    for (name, version) in &needed {
        if !known.contains(&(name.as_str(), version.as_str())) {
            b.out.problems.push(format!("{name} {version}: `cargo tree` lists it and `cargo metadata` does not"));
        }
    }
    let mut packages: Vec<&Package> = inputs.packages.iter().filter(|p| needed.contains(&(p.name.clone(), p.version.clone()))).collect();
    packages.sort_by(|a, c| (&a.name, &a.version).cmp(&(&c.name, &c.version)));
    let mut native_seen: BTreeSet<String> = BTreeSet::new();
    for pkg in packages {
        if pkg.own {
            b.out.own.push(pkg.name.clone());
            continue;
        }
        if pkg.native {
            native_seen.insert(pkg.name.clone());
        }
        if let Some(entry) = b.entry_of(pkg) {
            b.out.entries.push(entry);
        }
    }
    b.check_policy_lists(&native_seen, check_lists);
    sort_texts(&mut b.out);
    b.out
}

/// Puts the texts in an order that does not depend on which crate was read first: by title, then by the first crate that carries each. The entries' places follow.
fn sort_texts(out: &mut Assembly) {
    let mut order: Vec<usize> = (0..out.texts.len()).collect();
    let key = |at: &usize| out.texts.get(*at).map(|t| (t.title.clone(), t.users.iter().next().cloned(), t.body.clone()));
    order.sort_by_key(key);
    let mut place = vec![0usize; order.len()];
    for (new, old) in order.iter().enumerate() {
        if let Some(slot) = place.get_mut(*old) {
            *slot = new;
        }
    }
    let sorted: Vec<Text> = order.iter().filter_map(|old| out.texts.get(*old).cloned()).collect();
    out.texts = sorted;
    for entry in &mut out.entries {
        entry.texts = entry.texts.iter().map(|old| place.get(*old).copied().unwrap_or(*old)).collect();
        entry.texts.sort_unstable();
    }
}

fn used_in(pkg: &Package, builds: &[Build]) -> Vec<(String, Vec<usize>)> {
    let key = (pkg.name.clone(), pkg.version.clone());
    // The programs in the order the first build lists them, so that the line does not depend on which build is read first.
    let order: Vec<&String> = builds.first().map(|b| b.programs.iter().map(|(p, _)| p).collect()).unwrap_or_default();
    let mut programs: Vec<(String, Vec<usize>)> = Vec::new();
    for program in order {
        let places: Vec<usize> = builds
            .iter()
            .enumerate()
            .filter(|(_, build)| build.programs.iter().any(|(p, crates)| p == program && crates.contains(&key)))
            .map(|(at, _)| at)
            .collect();
        if !places.is_empty() {
            programs.push((program.clone(), places));
        }
    }
    programs
}
