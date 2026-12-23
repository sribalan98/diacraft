//! The sections of one key in a sheet. A drawing may hold two sections of one name and number (`Character` twice, `Geometry` 0 twice), and the attribute of the extension that carries a section
//! is named by that key. So **a key is carried whole**: its attribute holds every section of the key in the order of the sheet, and what is read of it stands in the
//! place of every section the sheet has of the key.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Section, SectionKey};

/// The key of a section: its name, shared by a count, and its number.
fn key_of(section: &Section) -> SectionKey {
    SectionKey { name: section.name.clone(), ix: section.ix }
}

/// Whether two of `sections` have one key.
pub(crate) fn any(sections: &[Arc<Section>]) -> bool {
    let mut seen: HashSet<(&str, Option<u32>)> = HashSet::with_capacity(sections.len());
    !sections.iter().all(|s| seen.insert((s.name.as_str(), s.ix)))
}

/// The sections `changed` of a sheet that holds `all`, each with the others of its key: one of two that differs takes both with it. The order is that of `all` when a key repeats, and that of
/// `changed` when none does.
pub(crate) fn with_twins(changed: Vec<Arc<Section>>, all: &[Arc<Section>]) -> Vec<Arc<Section>> {
    if changed.is_empty() || !any(all) {
        return changed;
    }
    let keys: HashSet<SectionKey> = changed.iter().map(|s| key_of(s)).collect();
    all.iter().filter(|s| keys.contains(&key_of(s))).cloned().collect()
}

/// The sections by their keys, each key once in the order of its first section, and the sections of a key in the order they have.
pub(crate) fn by_key(sections: &[Arc<Section>]) -> Vec<(SectionKey, Vec<Arc<Section>>)> {
    let mut places: HashMap<SectionKey, usize> = HashMap::with_capacity(sections.len());
    let mut keys: Vec<(SectionKey, Vec<Arc<Section>>)> = Vec::with_capacity(sections.len());
    for section in sections {
        let key = key_of(section);
        let at = *places.entry(key.clone()).or_insert(keys.len());
        match keys.get_mut(at) {
            Some((_, held)) => held.push(Arc::clone(section)),
            None => keys.push((key, vec![Arc::clone(section)])),
        }
    }
    keys
}

/// Puts the sections `put` over `sections`: the first of each key takes the place of the first the list has of it, any other the list has of the key goes, and the rest of `put` is
/// put last. The work is linear in the two lists.
pub(crate) fn put_over(sections: &mut Vec<Arc<Section>>, put: Vec<Arc<Section>>) {
    if put.is_empty() {
        return;
    }
    let mut first: HashMap<SectionKey, usize> = HashMap::with_capacity(put.len());
    for (at, section) in put.iter().enumerate() {
        first.entry(key_of(section)).or_insert(at);
    }
    let mut placed: HashSet<usize> = HashSet::new();
    sections.retain_mut(|held| {
        let Some(at) = first.get(&key_of(held)).copied() else { return true };
        match put.get(at).filter(|_| placed.insert(at)) {
            Some(section) => {
                *held = Arc::clone(section);
                true
            }
            None => false,
        }
    });
    sections.extend(put.into_iter().enumerate().filter(|(at, _)| !placed.contains(at)).map(|(_, section)| section));
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/section_twins/tests.rs"]
mod tests;
