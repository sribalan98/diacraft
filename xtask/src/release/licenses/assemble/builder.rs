//! The builder of the licence assembly: each crate's licences, files and texts, and the policy entries used.

use super::{Assembly, Entry, Package, Text, used_in};
use crate::release::licenses::assemble::inputs::Inputs;
use crate::release::licenses::assemble::kept::Kept;
use crate::release::licenses::classify::{class_of_id, classes, squash, standard_text, title};
use crate::release::licenses::files::{Found, Place, discover, is_notice_name, read_listed};
use crate::release::licenses::policy::{LISTED_FILES, NATIVE_CODE, REVIEWED_FILES, SKIPPED_FILES};
use crate::release::licenses::spdx;
use crate::release::licenses::spdx::Expr;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// The name in `Found::rel` of a text that no file of the crate carries: the standard text of the licence.
pub const STANDARD: &str = "standard text";

pub(super) struct Builder<'a> {
    pub(super) inputs: &'a Inputs,
    pub(super) out: Assembly,
    /// The squashed text of each registered text, to its place in `out.texts`.
    pub(super) keys: BTreeMap<String, usize>,
    /// The entries of the skip and review lists that matched a file.
    pub(super) policy_used: BTreeSet<(String, String)>,
}

impl Builder<'_> {
    /// One crate: its licences chosen, its files found and kept, its texts registered.
    pub(super) fn entry_of(&mut self, pkg: &Package) -> Option<Entry> {
        let who = format!("{} {}", pkg.name, pkg.version);
        let Some(expression) = pkg.license.clone() else {
            self.out.problems.push(format!("{who}: its manifest has no licence expression"));
            return None;
        };
        let expr = match spdx::parse(&expression) {
            Ok(expr) => expr,
            Err(e) => {
                self.out.problems.push(format!("{who}: {e}"));
                return None;
            }
        };
        let allowed = &self.inputs.allowed;
        let chosen = match spdx::choose(&expr, &|id| allowed.permits(&pkg.name, id)) {
            Ok(chosen) => chosen,
            Err(refused) => {
                let refused: BTreeSet<String> = refused.into_iter().collect();
                self.out.problems.push(format!(
                    "{who}: its licence `{expression}` offers nothing that deny.toml allows (not allowed: {})",
                    refused.into_iter().collect::<Vec<_>>().join(", ")
                ));
                return None;
            }
        };
        let files = self.files_of(pkg, &who)?;
        let mut kept = self.select(pkg, &who, &expr, &chosen, files);
        self.add_standard_texts(pkg, &who, &chosen, &mut kept);
        let mut texts: Vec<usize> = kept.into_iter().map(|k| self.register(&who, k, &chosen)).collect();
        texts.sort_unstable();
        texts.dedup();
        Some(Entry {
            name: pkg.name.clone(),
            version: pkg.version.clone(),
            expression,
            notes: notes_of(pkg, &chosen, &self.policy_used),
            chosen,
            link: link_of(pkg),
            texts,
            used_in: used_in(pkg, &self.inputs.builds),
        })
    }

    /// The licence files on disk for a crate, with the ones its policy lists added. A folder that cannot be read is a problem.
    fn files_of(&mut self, pkg: &Package, who: &str) -> Option<Vec<Found>> {
        let stop = checkout_root(pkg);
        let mut files = match discover(&pkg.dir, stop.as_deref()) {
            Ok(files) => files,
            Err(e) => {
                self.out.problems.push(format!("{who}: {e}"));
                return None;
            }
        };
        if let Some((_, rels)) = LISTED_FILES.iter().find(|(name, _)| *name == pkg.name) {
            match read_listed(&pkg.dir, rels) {
                Ok(listed) => files.extend(listed),
                Err(e) => {
                    self.out.problems.push(format!("{who}: {e}"));
                    return None;
                }
            }
        }
        Some(files)
    }

    /// Which of the files go in the notices.
    fn select(&mut self, pkg: &Package, who: &str, expr: &Expr, chosen: &[String], files: Vec<Found>) -> Vec<Kept> {
        let chosen_classes: BTreeSet<String> = chosen.iter().map(|id| class_of_id(id)).collect();
        let offered: BTreeSet<String> = spdx::ids(expr).iter().map(|id| class_of_id(id)).collect();
        let mut kept = Vec::new();
        for found in files {
            let name = found.rel.rsplit('/').next().unwrap_or(&found.rel).to_owned();
            let policy_key = (pkg.name.clone(), found.rel.clone());
            if SKIPPED_FILES.iter().any(|(krate, rel, _)| *krate == pkg.name && *rel == found.rel) {
                self.policy_used.insert(policy_key);
                continue;
            }
            if is_notice_name(&name) {
                // A NOTICE file is part of the Apache License's terms (4d), and the way a crate says what it has adapted from others. One of the repository that
                // holds the crate, for all its crates, is not part of the terms a crate is used under unless that is the Apache License.
                if found.place != Place::Above || chosen_classes.contains("Apache-2.0") {
                    kept.push(Kept { classes: Vec::new(), found });
                }
                continue;
            }
            let cs: Vec<String> = classes(&found.text).into_iter().map(str::to_owned).collect();
            if cs.is_empty() {
                self.out.warnings.push(format!("{who}: {} is a licence text this tool does not recognise; it is listed as it is", found.rel));
                kept.push(Kept { classes: cs, found });
            } else if cs.iter().any(|c| chosen_classes.contains(c)) {
                kept.push(Kept { classes: cs, found });
            } else if cs.iter().all(|c| offered.contains(c)) {
                // A licence the crate offers and DiaCraft does not use (the other half of `MIT OR GPL-2.0`).
            } else if cs.iter().any(|c| self.inputs.allowed.permits(&pkg.name, c)) {
                kept.push(Kept { classes: cs, found });
            } else if REVIEWED_FILES.iter().any(|(krate, rel, _)| *krate == pkg.name && *rel == found.rel) {
                self.policy_used.insert(policy_key);
                kept.push(Kept { classes: cs, found });
            } else {
                self.out.problems.push(format!(
                    "{who}: {} is {} text, which deny.toml does not allow (if it is not compiled into a program, or is reviewed, say so in xtask/src/release/licenses/policy.rs)",
                    found.rel,
                    cs.iter().map(|c| title(c)).collect::<Vec<_>>().join(" and ")
                ));
            }
        }
        kept
    }

    /// The text of each licence a crate is used under that none of its files carries: the standard text, or a problem.
    fn add_standard_texts(&mut self, pkg: &Package, who: &str, chosen: &[String], kept: &mut Vec<Kept>) {
        for id in chosen {
            let class = class_of_id(id);
            if kept.iter().any(|k| k.classes.contains(&class)) {
                continue;
            }
            match standard_text(&class, &holders_of(pkg)) {
                Some(text) => kept.push(Kept { classes: vec![class], found: Found { rel: STANDARD.to_owned(), text, place: Place::Own } }),
                // A licence this tool has no words for, and a licence file it could not tell: the file is listed, and the warning says so.
                None if kept.iter().any(Kept::is_unrecognised) => {}
                None => self.out.problems.push(format!("{who}: it ships no text of {id}, and there is no standard text of it to use in its place")),
            }
        }
    }

    /// Puts a text in the list once, and returns its place.
    fn register(&mut self, who: &str, kept: Kept, chosen: &[String]) -> usize {
        let name = kept.found.rel.rsplit('/').next().unwrap_or(&kept.found.rel).to_owned();
        let file = if kept.found.rel == STANDARD { STANDARD.to_owned() } else { name };
        let notice = is_notice_name(&file);
        let key = squash(&kept.found.text);
        let at = match self.keys.get(&key) {
            Some(at) => *at,
            None => {
                let class = kept.classes.iter().find(|c| chosen.iter().any(|id| class_of_id(id) == **c)).or_else(|| kept.classes.first());
                let heading = if notice { "Notice" } else { class.map_or("Licence text", |c| title(c)) };
                self.out.texts.push(Text {
                    title: heading.to_owned(),
                    body: kept.found.text.trim().to_owned(),
                    users: BTreeSet::new(),
                    files: BTreeSet::new(),
                });
                self.keys.insert(key, self.out.texts.len() - 1);
                self.out.texts.len() - 1
            }
        };
        if let Some(text) = self.out.texts.get_mut(at) {
            text.users.insert(who.to_owned());
            text.files.insert(file);
        }
        at
    }

    /// The lists of `policy.rs`: a native-code crate in a build must be listed, and an entry of a list that matched nothing is stale.
    pub(super) fn check_policy_lists(&mut self, native_seen: &BTreeSet<String>, check_stale: bool) {
        for name in native_seen {
            if !NATIVE_CODE.iter().any(|(krate, _)| krate == name) {
                self.out.problems.push(format!(
                    "{name}: it compiles C or C++ code into a program; say what it compiles and where its notice is in NATIVE_CODE (xtask/src/release/licenses/policy.rs)"
                ));
            }
        }
        if !check_stale {
            return;
        }
        let in_build = |entries: &[Entry], name: &str| entries.iter().any(|e| e.name == name);
        for (krate, _) in NATIVE_CODE {
            if in_build(&self.out.entries, krate) && !native_seen.contains(*krate) {
                self.out.problems.push(format!("NATIVE_CODE lists {krate}, which has no build dependency on cc or cmake: remove the entry"));
            }
        }
        for (krate, rel, _) in SKIPPED_FILES.iter().chain(REVIEWED_FILES.iter()) {
            if in_build(&self.out.entries, krate) && !self.policy_used.contains(&((*krate).to_owned(), (*rel).to_owned())) {
                self.out.problems.push(format!("policy.rs lists {krate}/{rel}, which the crate does not have: remove the entry"));
            }
        }
    }
}

/// For a crate in a git checkout (`.../checkouts/<repository>/<revision>/crates/x`), the root of the checkout: its licence is kept there.
fn checkout_root(pkg: &Package) -> Option<PathBuf> {
    if !pkg.source.as_deref().is_some_and(|s| s.starts_with("git+")) {
        return None;
    }
    pkg.dir.ancestors().find(|a| a.parent().and_then(|p| p.parent()).and_then(|g| g.file_name()).is_some_and(|n| n == "checkouts")).map(PathBuf::from)
}

/// The copyright holders written on a standard text: the authors of the crate's manifest, without their addresses.
fn holders_of(pkg: &Package) -> String {
    let names: Vec<String> = pkg.authors.iter().map(|a| a.split('<').next().unwrap_or(a).trim().to_owned()).filter(|a| !a.is_empty()).collect();
    if names.is_empty() { format!("the authors of {}", pkg.name) } else { names.join(", ") }
}

/// What is said about a crate besides its licence.
fn notes_of(pkg: &Package, chosen: &[String], policy_used: &BTreeSet<(String, String)>) -> Vec<String> {
    let mut notes = Vec::new();
    if chosen.iter().any(|id| id == "MPL-2.0") {
        notes.push(format!(
            "Mozilla Public License 2.0: this crate is used as published, unmodified. Its source code is available from {}.",
            source_link(pkg)
        ));
    }
    if let Some((_, what)) = NATIVE_CODE.iter().find(|(name, _)| *name == pkg.name) {
        notes.push(format!("C code: it {what}."));
    }
    for (krate, rel, why) in REVIEWED_FILES {
        if *krate == pkg.name && policy_used.contains(&(pkg.name.clone(), (*rel).to_owned())) {
            notes.push(format!("{rel}: {why}."));
        }
    }
    notes
}

/// Where the source of a crate is: its page on crates.io, or its git address.
fn source_link(pkg: &Package) -> String {
    match pkg.source.as_deref() {
        Some(s) if s.starts_with("registry+") => format!("https://crates.io/crates/{}/{}", pkg.name, pkg.version),
        Some(s) if s.starts_with("git+") => s.trim_start_matches("git+").split(['?', '#']).next().unwrap_or(s).to_owned(),
        _ => pkg.repository.clone().unwrap_or_else(|| format!("https://crates.io/crates/{}", pkg.name)),
    }
}

/// The address listed beside a crate: its repository, else where its source is.
fn link_of(pkg: &Package) -> String {
    pkg.repository.clone().filter(|r| !r.trim().is_empty()).unwrap_or_else(|| source_link(pkg))
}
