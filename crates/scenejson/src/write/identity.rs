//! The ids and seeds of a scene's elements: those kept from the scene a drawing was opened from, and new ones.
mod stream;
mod streams;

pub use stream::Stream;
use streams::Streams;

use std::collections::{HashMap, HashSet};

use super::Draft;

/// The largest seed, and the largest `versionNonce`.
const MOST: u64 = (1 << 31) - 1;

/// A group of a [`super::Writer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Group(pub(super) usize);

/// What a drawing kept of the element a shape was opened from, as its rows hold it: not checked yet.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kept {
    pub id: Option<String>,
    pub seed: Option<f64>,
}

/// How an element is known in its scene.
pub(super) struct Known {
    pub id: String,
    pub seed: u64,
    pub nonce: u64,
}
pub(super) struct Named {
    pub elements: Vec<Known>,
    pub groups: Vec<String>,
}

/// The seed `n` gives: from 1, as the source editor's hand-drawn look has none for 0.
pub(super) fn seed(n: u64) -> u64 {
    n % MOST + 1
}
/// The seed a drawing kept, when it is one the source editor could have written.
pub(super) fn kept_seed(seed: f64) -> Option<u64> {
    // The range first: the fraction of an infinity is no number.
    ((1.0..=MOST as f64).contains(&seed) && seed.fract() == 0.).then_some(seed as u64)
}

/// Every element and group named. A kept id of 1 to `most` bytes is given back to the first element in the order of the array that holds it. Every such id is known before a new one is drawn: a
/// new shape can draw the very id that an earlier save gave another shape, since both come from the same series.
pub(super) fn name(drafts: &[Draft], groups: &[Stream], most: usize) -> Named {
    let mut taken = HashSet::new();
    let kept: Vec<Option<&String>> = drafts
        .iter()
        .map(|draft| draft.kept.id.as_ref().filter(|id| (1..=most).contains(&id.len())).filter(|id| taken.insert((*id).clone())))
        .collect();
    let mut streams = Streams(HashMap::new());
    let elements = drafts
        .iter()
        .zip(kept)
        .map(|(draft, kept)| {
            let id = kept.cloned().unwrap_or_else(|| streams.new_id(draft.stream, &mut taken));
            let fresh = seed(streams.draw(draft.stream));
            let nonce = streams.draw(draft.stream) % (MOST + 1);
            Known { id, seed: draft.kept.seed.and_then(kept_seed).unwrap_or(fresh), nonce }
        })
        .collect();
    let groups = groups.iter().map(|stream| streams.new_id(*stream, &mut taken)).collect();
    Named { elements, groups }
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/scenejson/src/write/identity/kani_proofs.rs"]
mod kani_proofs;
