//! What of a shape's sections the extension carries when a save writes a change of them.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use diacraft_doc::{Section, SectionKey};

use super::{Followed, Tier2Delta, section_same_to_save};

/// The key of a section, as an attribute of the extension names it.
type Key<'a> = (&'a str, Option<u32>);

/// Puts into `delta` the sections of `b` that are not those of `a`, and the keys `a` has and `b` has not. A key with several sections is held against the same key's of `a` in their order.
pub(super) fn section_delta_into(a: &[Arc<Section>], b: &[Arc<Section>], followed: Followed, delta: &mut Tier2Delta, steps: &mut u64) {
    // Of two sections of one key, the first is compared with the first and the second with the second.
    let mut held: BTreeMap<Key<'_>, VecDeque<&Arc<Section>>> = BTreeMap::new();
    for s in a {
        *steps = steps.saturating_add(1);
        held.entry((s.name.as_str(), s.ix)).or_default().push_back(s);
    }
    let mut kept: BTreeMap<Key<'_>, &Arc<Section>> = BTreeMap::new();
    let mut carried: BTreeSet<Key<'_>> = BTreeSet::new();
    for s in b {
        *steps = steps.saturating_add(1);
        let key = (s.name.as_str(), s.ix);
        kept.entry(key).or_insert(s);
        match held.get_mut(&key).and_then(VecDeque::pop_front) {
            Some(o) if Arc::ptr_eq(o, s) || section_same_to_save(followed, o, s, steps) => {}
            _ => {
                carried.insert(key);
                delta.sections.push(Arc::clone(s));
            }
        }
    }
    for (key, left) in held {
        *steps = steps.saturating_add(1);
        let Some(first) = left.front() else { continue };
        match kept.get(&key) {
            None => delta.removed_sections.push(SectionKey { name: first.name.clone(), ix: first.ix }),
            // The key has fewer sections than it had: what is left of it is carried in the place of them all.
            Some(now) if carried.insert(key) => delta.sections.push(Arc::clone(now)),
            Some(_) => {}
        }
    }
}
