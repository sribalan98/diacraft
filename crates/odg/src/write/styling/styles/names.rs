//! The names of the automatic styles of both parts, and what a new name is made from.

use crate::write::markup::scan::Fam;

use crate::write::styling::styles::split_number;

use std::collections::{HashMap, HashSet};

/// The names of the automatic styles of both parts, and what a new name is made from: the prefix most of the file's
/// automatic styles of the family use, and one more than the largest number any of them has with it in either part (`content.xml` and `styles.xml`).
/// Nothing is renumbered.
#[derive(Clone, Debug, Default)]
pub(crate) struct Names {
    pub(super) taken: HashSet<String>,
    series: HashMap<u8, Series>,
}

/// The prefix and numbers new names of one family are made from.
#[derive(Clone, Debug)]
struct Series {
    prefix: String,
    max: u64,
}

impl Names {
    /// The names of `defs`, of the automatic styles of one part: kept for the numbering of new ones.
    pub(crate) fn add_all<'n>(&mut self, names: impl Iterator<Item = (Fam, &'n str)>) {
        let mut counts: HashMap<(u8, String), u64> = HashMap::new();
        let mut maxes: HashMap<(u8, String), u64> = HashMap::new();
        for (family, name) in names {
            self.taken.insert(name.to_owned());
            if let Some((prefix, n)) = split_number(name) {
                let key = (family_key(family), prefix.to_owned());
                *counts.entry(key.clone()).or_insert(0) += 1;
                let m = maxes.entry(key).or_insert(0);
                *m = (*m).max(n);
            }
        }
        // The prefix most used per family (the least, by text, among equals, so that the same file gives the same name), and the largest
        // number of that prefix.
        for key in 0..=6u8 {
            let best = counts.iter().filter(|((k, _), _)| *k == key).max_by(|(a, x), (b, y)| x.cmp(y).then_with(|| b.1.cmp(&a.1)));
            if let Some(((_, prefix), _)) = best {
                let max = maxes.get(&(key, prefix.clone())).copied().unwrap_or(0);
                let slot = self.series.entry(key).or_insert_with(|| Series { prefix: prefix.clone(), max });
                if slot.prefix == *prefix {
                    slot.max = slot.max.max(max);
                }
            }
        }
    }

    /// Takes `names` out of what [`Names::next`] gives, and out of every series (the names of the common styles of the file).
    pub(crate) fn avoid(&mut self, names: &[String]) {
        self.taken.extend(names.iter().cloned());
    }

    /// The prefixes new names are made with: those of the series the file has, and LibreOffice's.
    pub(crate) fn prefixes(&self) -> HashSet<String> {
        let mut out: HashSet<String> = self.series.values().map(|s| s.prefix.clone()).collect();
        out.extend(
            [Fam::Graphic, Fam::Paragraph, Fam::Text, Fam::DrawingPage, Fam::Other, Fam::Layout, Fam::List].map(|f| default_prefix(f).to_owned()),
        );
        out
    }

    /// A new name for a style of `family`: its prefix and one more than the largest number in use, and one no style of either part has.
    pub(crate) fn next(&mut self, family: Fam) -> String {
        let key = family_key(family);
        let series = self.series.entry(key).or_insert_with(|| Series { prefix: default_prefix(family).to_owned(), max: 0 });
        loop {
            series.max = series.max.saturating_add(1);
            let name = format!("{}{}", series.prefix, series.max);
            if self.taken.insert(name.clone()) {
                return name;
            }
        }
    }
}

fn family_key(f: Fam) -> u8 {
    match f {
        Fam::Graphic => 0,
        Fam::Paragraph => 1,
        Fam::Text => 2,
        Fam::DrawingPage => 3,
        Fam::Other => 4,
        Fam::Layout => 5,
        Fam::List => 6,
    }
}

/// The prefix LibreOffice gives a family's automatic styles, and `T` for the text styles it was not seen to make.
fn default_prefix(f: Fam) -> &'static str {
    match f {
        Fam::Graphic => "gr",
        Fam::Paragraph => "P",
        Fam::Text => "T",
        Fam::DrawingPage => "dp",
        Fam::Other => "S",
        Fam::Layout => "PM",
        Fam::List => "L",
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/styles/names/tests.rs"]
mod tests;
