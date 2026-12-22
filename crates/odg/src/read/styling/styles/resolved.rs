//! What a style's chain gives each property: the nearest style within [`MAX_CHAIN`] steps that sets it.

use crate::read::styling::styles::Found;
use crate::read::styling::styles::Key;
use crate::read::styling::styles::Kind;
use crate::read::styling::styles::MAX_CHAIN;
use crate::read::styling::styles::P;
use diacraft_sort::SharedSort as _;

/// What a style's chain gives each property: the nearest style within [`MAX_CHAIN`] steps that sets it. Sorted by key.
#[derive(Debug, Default)]
pub(crate) struct Resolved {
    pub(super) entries: Vec<(Key, Found)>,
    /// The nearest style that holds tab stops.
    pub(super) tabs: Option<Found>,
}

impl Resolved {
    pub(crate) fn get(&self, kind: Kind, p: P) -> Option<Found> {
        self.entries.binary_search_by(|(k, _)| k.cmp(&(kind, p))).ok().and_then(|at| self.entries.get(at)).map(|(_, f)| *f)
    }

    pub(crate) fn tabs(&self) -> Option<Found> {
        self.tabs
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the chain gives any of the twelve language properties. They are the last of the text properties by their order ([`P`]) and the text properties the last of all, so the last entry
    /// says it: no walk.
    pub(crate) fn has_language(&self) -> bool {
        self.entries.last().is_some_and(|((kind, p), _)| *kind == Kind::Text && p.is_language())
    }

    /// Every property the chain gives, and where.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &((Kind, P), Found)> {
        self.entries.iter()
    }

    /// `layers`, nearest first, as one: each property from the first layer that gives it, as a view walking them would find it. A value's
    /// depth becomes its layer's place times one more than the longest chain, plus its own, so that a nearer layer stays nearer.
    pub(crate) fn flattened(layers: &[&Resolved]) -> Resolved {
        let mut entries = Vec::with_capacity(layers.iter().map(|l| l.entries.len()).sum());
        let far = |at: usize, found: Found| Found { style: found.style, depth: at.saturating_mul(MAX_CHAIN + 1).saturating_add(found.depth) };
        for (at, layer) in layers.iter().enumerate() {
            entries.extend(layer.entries.iter().map(|(key, found)| (*key, far(at, *found))));
        }
        // A stable sort keeps the nearest first among equal keys, and the rest go.
        entries.shared_sort_by_key(|e| e.0);
        entries.dedup_by(|a, b| a.0 == b.0);
        let tabs = layers.iter().enumerate().find_map(|(at, l)| l.tabs.map(|f| far(at, f)));
        Resolved { entries, tabs }
    }
}
