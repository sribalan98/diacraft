//! The phases of one pair of the walk: its equal runs, its matches, its moves and its own content.

use std::collections::{HashMap, VecDeque};
use std::ops::Range;

use diacraft_container::xml::El;

use super::{
    DiffWork, ElementChange, ElementPath, Flat, Moved, Report, Side, attribute_changes, blanks, content, interleaving, longest_ordered, path,
};

pub(super) struct Pair<'a, 'f, 't, 'b> {
    pub(super) fa: &'f Flat<'t>,
    pub(super) fb: &'f Flat<'t>,
    pub(super) ca: Vec<usize>,
    pub(super) cb: Vec<usize>,
    pub(super) pa: Vec<(usize, bool)>,
    pub(super) pb: Vec<(usize, bool)>,
    pub(super) ia: usize,
    pub(super) ib: usize,
    pub(super) ea: &'t El,
    pub(super) eb: &'t El,
    pub(super) sa: usize,
    pub(super) sb: usize,
    pub(super) left: &'a mut Side<'f, 't>,
    pub(super) right: &'a mut Side<'f, 't>,
    pub(super) report: &'a mut Report<'b>,
    pub(super) work: &'a mut DiffWork,
    pub(super) listed_something: bool,
    pub(super) pushed: Vec<(usize, usize, usize, usize)>,
}

pub(super) struct Matches {
    partner_a: Vec<Option<usize>>,
    taken_b: Vec<bool>,
    pub(super) matched: Vec<(usize, usize)>,
}

pub(super) fn equal_ranges(pair: &Pair<'_, '_, '_, '_>) -> (Range<usize>, Range<usize>) {
    // The equal runs at the front and at the back.
    let (na, nb) = (pair.ca.len(), pair.cb.len());
    let same = |(x, y): &(&usize, &usize)| pair.fa.digest(**x) == pair.fb.digest(**y);
    // The run at the front ends where either side does; the run at the back may not reach into it.
    let front = pair.ca.iter().zip(&pair.cb).take_while(same).count();
    let back = pair.ca.iter().rev().zip(pair.cb.iter().rev()).take(na.min(nb) - front).take_while(same).count();
    (front..na - back, front..nb - back)
}

pub(super) fn digest_matches(pair: &Pair<'_, '_, '_, '_>, ma: &Range<usize>, mb: &Range<usize>) -> Matches {
    // Children equal to one on the other side, matched in order by digest.
    let mut by_digest: HashMap<u128, VecDeque<usize>> = HashMap::new();
    for y in mb.clone() {
        if let Some(&c) = pair.cb.get(y) {
            by_digest.entry(pair.fb.digest(c)).or_default().push_back(y);
        }
    }
    let mut partner_a: Vec<Option<usize>> = vec![None; pair.ca.len()];
    let mut taken_b: Vec<bool> = vec![false; pair.cb.len()];
    let mut matched: Vec<(usize, usize)> = Vec::new();
    for x in ma.clone() {
        let Some(&c) = pair.ca.get(x) else { continue };
        if let Some(y) = by_digest.get_mut(&pair.fa.digest(c)).and_then(VecDeque::pop_front) {
            matched.push((x, y));
            if let Some(slot) = partner_a.get_mut(x) {
                *slot = Some(y);
            }
            if let Some(slot) = taken_b.get_mut(y) {
                *slot = true;
            }
        }
    }
    Matches { partner_a, taken_b, matched }
}

pub(super) fn note_moved(pair: &mut Pair<'_, '_, '_, '_>, matched: &[(usize, usize)]) {
    // Those outside the longest run that keeps its order moved.
    let kept = longest_ordered(matched, pair.work);
    for (k, &(x, y)) in matched.iter().enumerate() {
        if kept.get(k).copied().unwrap_or(false) {
            continue;
        }
        pair.listed_something = true;
        pair.report.part.counts.moved += 1;
        if pair.report.take() {
            let (Some(&c), Some(&d)) = (pair.ca.get(x), pair.cb.get(y)) else { continue };
            let from = pair.left.step(pair.sa, c, pair.pa.get(x).copied().unwrap_or((1, false)));
            let to = pair.right.step(pair.sb, d, pair.pb.get(y).copied().unwrap_or((1, false)));
            let moved = Moved { from: path(&pair.left.segs, from, pair.work), to: path(&pair.right.segs, to, pair.work) };
            pair.report.part.moved.push(moved);
        }
    }
}

pub(super) fn by_name(pair: &mut Pair<'_, '_, '_, '_>, ma: &Range<usize>, mb: &Range<usize>, matches: &mut Matches) {
    // The rest matched by name, in order.
    let mut by_name: HashMap<&str, VecDeque<usize>> = HashMap::new();
    for y in mb.clone() {
        if matches.taken_b.get(y).copied().unwrap_or(true) {
            continue;
        }
        if let Some(el) = pair.cb.get(y).and_then(|&c| pair.fb.el(c)) {
            by_name.entry(el.name.as_str()).or_default().push_back(y);
        }
    }
    let mut pushed = Vec::new();
    for x in ma.clone() {
        if matches.partner_a.get(x).copied().flatten().is_some() {
            continue;
        }
        let Some(&c) = pair.ca.get(x) else { continue };
        let name = pair.fa.el(c).map_or("", |el| el.name.as_str());
        pair.listed_something = true;
        match by_name.get_mut(name).and_then(VecDeque::pop_front) {
            Some(y) => {
                if let Some(slot) = matches.taken_b.get_mut(y) {
                    *slot = true;
                }
                let Some(&d) = pair.cb.get(y) else { continue };
                let from = pair.left.step(pair.sa, c, pair.pa.get(x).copied().unwrap_or((1, false)));
                let to = pair.right.step(pair.sb, d, pair.pb.get(y).copied().unwrap_or((1, false)));
                pushed.push((c, d, from, to));
            }
            None => {
                pair.report.part.counts.removed += 1;
                if pair.report.take() {
                    let at = pair.left.step(pair.sa, c, pair.pa.get(x).copied().unwrap_or((1, false)));
                    pair.report.part.removed.push(path(&pair.left.segs, at, pair.work));
                }
            }
        }
    }
    for y in mb.clone() {
        if matches.taken_b.get(y).copied().unwrap_or(true) {
            continue;
        }
        let Some(&d) = pair.cb.get(y) else { continue };
        pair.listed_something = true;
        pair.report.part.counts.added += 1;
        if pair.report.take() {
            let at = pair.right.step(pair.sb, d, pair.pb.get(y).copied().unwrap_or((1, false)));
            pair.report.part.added.push(path(&pair.right.segs, at, pair.work));
        }
    }
    pair.pushed = pushed;
}

pub(super) fn note_own(pair: &mut Pair<'_, '_, '_, '_>) {
    // The pair's own attributes and content.
    let (attributes, attribute_labels, attribute_count, reordered) = attribute_changes((pair.fa, pair.ia), (pair.fb, pair.ib));
    let own = content(pair.ea) != content(pair.eb);
    let blanks = blanks(pair.ea) != blanks(pair.eb);
    if attribute_count > 0 || reordered || own {
        pair.report.part.counts.changed += 1;
        if pair.report.take() {
            let ElementPath { path, label } = path(&pair.left.segs, pair.sa, pair.work);
            let change = ElementChange { path, label, attributes, attribute_labels, attribute_count, reordered, text: own };
            pair.report.part.changed.push(change);
        }
    } else if blanks || !pair.listed_something {
        // Nothing else of this pair differs, so its digests differ by its white space, or by how its content and children interleave.
        let interleaved = !blanks && interleaving(pair.ea) != interleaving(pair.eb);
        if interleaved {
            pair.report.part.counts.changed += 1;
            if pair.report.take() {
                let ElementPath { path, label } = path(&pair.left.segs, pair.sa, pair.work);
                let change = ElementChange {
                    path,
                    label,
                    attributes: Vec::new(),
                    attribute_labels: Vec::new(),
                    attribute_count: 0,
                    reordered: false,
                    text: true,
                };
                pair.report.part.changed.push(change);
            }
        } else {
            pair.report.part.counts.whitespace += 1;
            if pair.report.take() {
                pair.report.part.whitespace.push(path(&pair.left.segs, pair.sa, pair.work));
            }
        }
    }
}
