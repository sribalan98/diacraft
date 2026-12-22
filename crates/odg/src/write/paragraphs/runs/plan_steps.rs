//! The phases of the plan that sets the paragraphs of a file beside those of the model.

use std::hash::BuildHasher;
use std::ops::Range;

use super::{Step, View, bucket_bits};

/// What one look of the middle needs.
pub(super) struct Lookup<'a, S> {
    pub(super) hasher: &'a S,
    pub(super) old: &'a [View],
    pub(super) new: &'a [View],
    pub(super) old_mid: Range<usize>,
    pub(super) new_mid: Range<usize>,
    pub(super) places: &'a [(u64, usize)],
    pub(super) bits: u32,
    pub(super) starts: &'a [usize],
    pub(super) steps: &'a mut u64,
    pub(super) looked: &'a mut u64,
}

/// A bucket for about each place (at most 2^22): the bits of a hash, the top bits of the hash, and where in the sorted list the places of each bucket start.
fn bucket_of(bits: u32, hash: u64) -> usize {
    usize::try_from(hash >> (u64::BITS - bits)).unwrap_or(0)
}

/// The places of a bucket list: its bits and where each bucket starts.
pub(super) fn bucket_starts(places: &[(u64, usize)]) -> (u32, Vec<usize>) {
    let bits = bucket_bits(places.len());
    let mut starts: Vec<usize> = vec![0; (1usize << bits) + 1];
    for (hash, _) in places {
        if let Some(count) = starts.get_mut(bucket_of(bits, *hash) + 1) {
            *count += 1;
        }
    }
    let mut sum = 0usize;
    for start in &mut starts {
        sum += *start;
        *start = sum;
    }
    (bits, starts)
}

/// The paragraphs alike at the head and at the tail are kept.
pub(super) fn head_and_tail(old: &[View], new: &[View], out: &mut Vec<Step>) -> (Range<usize>, Range<usize>, usize) {
    let head = old.iter().zip(new).take_while(|(a, b)| a.same(b)).count();
    let tail = old[head..].iter().rev().zip(new[head..].iter().rev()).take_while(|(a, b)| a.same(b)).count();
    for k in 0..head {
        out.push(Step::Keep { old: k, new: k });
    }
    (head..old.len() - tail, head..new.len() - tail, tail)
}

/// In the middle, each paragraph of the model that is like a later paragraph of the file than the one matched before it is kept: by the characters first (the
/// file's paragraphs by a hash of their characters and then their place, so that the places of one text are together and in order), and the whole of a paragraph after.
pub(super) fn middle_places<S: BuildHasher>(hasher: &S, old: &[View], old_mid: Range<usize>) -> Vec<(u64, usize)> {
    let mut places: Vec<(u64, usize)> = old_mid.map(|k| (hasher.hash_one(old[k].chars.as_str()), k)).collect();
    places.sort_unstable();
    places
}

/// The place matched last, which is the floor: a later match is no earlier than it, and it is not matched twice.
pub(super) fn matched<S: BuildHasher>(lookup: Lookup<'_, S>) -> Vec<Option<usize>> {
    let Lookup { hasher, old, new, old_mid, new_mid, places, bits, starts, steps, looked } = lookup;
    let mut matched: Vec<Option<usize>> = vec![None; new_mid.len()];
    let mut floor = old_mid.start;
    let mut taken: Option<usize> = None;
    for (slot, j) in new_mid.clone().enumerate() {
        *steps = steps.saturating_add(1);
        let text = new[j].chars.as_str();
        let hash = hasher.hash_one(text);
        // The first place at or after the floor that has this text: the places of one hash that have another text (a collision) are passed over, and the place taken is not
        // looked at again.
        let bucket = bucket_of(bits, hash);
        let (from, to) = (starts.get(bucket).copied().unwrap_or(0), starts.get(bucket + 1).copied().unwrap_or(0));
        let mut at = from + places.get(from..to).unwrap_or_default().partition_point(|entry| *entry < (hash, floor));
        let found = loop {
            let Some(&(held, k)) = places.get(at) else { break None };
            *looked = looked.saturating_add(1);
            if held != hash {
                break None;
            }
            if taken != Some(k) && old[k].chars == text {
                break Some(k);
            }
            at += 1;
        };
        if let Some(k) = found
            && old[k].same(&new[j])
        {
            matched[slot] = Some(k);
            floor = k;
            taken = Some(k);
        }
    }
    matched
}

/// The gaps between two matches pair by place; what is left over is inserted or taken out.
pub(super) fn flush(out: &mut Vec<Step>, old_from: usize, until_old: usize, new_from: usize, new_to: usize) {
    let (mut o, mut n) = (old_from, new_from);
    while o < until_old && n < new_to {
        out.push(Step::Edit { old: o, new: n });
        o += 1;
        n += 1;
    }
    while o < until_old {
        out.push(Step::Remove { old: o });
        o += 1;
    }
    while n < new_to {
        out.push(Step::Insert { new: n });
        n += 1;
    }
}
