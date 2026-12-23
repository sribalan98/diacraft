//! The comparison of two canonical trees, step by step, with the path of the place being compared.

use std::cmp::Ordering;

use crate::work::Work;

use super::align;
use super::{CAttr, Canon, Found, Hash, Item, KeyedEl, Mark, PathSeg, QName, QUIET, Rules, Sink};

/// Most children of one element, between the start and the end that match, that are set side by side by what they are (`align.rs`), on either side: 262,144. A list of more is set side by side by
/// place, as every list was before, and counted in [`Work::canon_by_place`]; the count is then not less than the changes, and may be more. The work of the alignment is `n log n`
/// and what it holds is a few dozen bytes for each child on each side, so the cap keeps it small beside the trees; the part limits ([`MAX_COMPARE_ITEMS`](crate::canon::MAX_COMPARE_ITEMS)) are what bound a list in the end.
pub const MAX_ALIGNED: usize = 1 << 18;

/// Longest path a difference shows, in bytes: a deeper place ends in `/...`.
const MAX_PATH_BYTES: usize = 1024;

/// Most characters of one element or attribute name a path shows.
const MAX_NAME_IN_PATH: usize = 48;

/// The two lists of a middle and what [`align`] made of them.
struct Place<'p, 't> {
    a: &'p [Item<'t>],
    b: &'p [Item<'t>],
    /// The place of the middle among its parent's children.
    base: usize,
    /// For each child of the first list, the place of its match in the second.
    pub(super) a_partner: &'p [Option<usize>],
    /// For each child of the second list, whether it is matched.
    pub(super) b_matched: &'p [bool],
}

pub(super) struct Cmp<'t, 'w> {
    pub(super) sink: &'w mut Sink,
    pub(super) path: Vec<PathSeg<'t>>,
    pub(super) work: &'w mut Work,
    pub(super) rules: &'w Rules,
}

impl<'t> Cmp<'t, '_> {
    fn step(&mut self) {
        self.work.canon_steps = self.work.canon_steps.saturating_add(1);
    }

    fn record(&mut self, found: Found, tail: Option<PathSeg<'t>>) {
        let path = &self.path;
        self.sink.add(found, || render(path, tail));
    }

    pub(super) fn element(&mut self, a: &Canon<'t>, b: &Canon<'t>, seg: PathSeg<'t>) {
        if a.name != b.name {
            self.record(Found::Element, Some(seg));
            return;
        }
        self.path.push(seg);
        self.step();
        self.attributes(&a.attrs, &b.attrs);
        self.items(&a.items, &b.items);
        self.keyed(&a.keyed, &b.keyed);
        self.path.pop();
    }

    fn attributes(&mut self, a: &[CAttr<'t>], b: &[CAttr<'t>]) {
        let (mut i, mut j) = (0, 0);
        loop {
            self.step();
            let at = |seg: &CAttr<'t>| PathSeg { local: seg.name.local, mark: Mark::Attr, index: 0 };
            match (a.get(i), b.get(j)) {
                (None, None) => break,
                (Some(x), None) => {
                    self.record(Found::Attribute, Some(at(x)));
                    i += 1;
                }
                (None, Some(y)) => {
                    // What only the second document holds of a namespace that counts as nothing when extra is no difference.
                    if !y.quiet {
                        self.record(Found::Attribute, Some(at(y)));
                    }
                    j += 1;
                }
                (Some(x), Some(y)) => match x.name.cmp(&y.name) {
                    Ordering::Less => {
                        self.record(Found::Attribute, Some(at(x)));
                        i += 1;
                    }
                    Ordering::Greater => {
                        if !y.quiet {
                            self.record(Found::Attribute, Some(at(y)));
                        }
                        j += 1;
                    }
                    Ordering::Equal => {
                        Work::add(&mut self.work.canon_bytes, x.val.len().min(y.val.len()));
                        if x.val != y.val {
                            self.record(Found::Value, Some(at(x)));
                        }
                        i += 1;
                        j += 1;
                    }
                },
            }
        }
    }

    /// The ordered children: the start and the end that match (by hash) are paired, and what is between is paired by place, or is one
    /// [`Found::Order`] when it is the same children in another order. Every pair is compared in full.
    fn items(&mut self, a: &[Item<'t>], b: &[Item<'t>]) {
        let start = a.iter().zip(b).take_while(|(x, y)| x.hash() == y.hash()).count();
        let (a_start, a_rest) = a.split_at(start.min(a.len()));
        let (b_start, b_rest) = b.split_at(start.min(b.len()));
        let end = a_rest.iter().rev().zip(b_rest.iter().rev()).take_while(|(x, y)| x.hash() == y.hash()).count();
        let (a_mid, a_end) = a_rest.split_at(a_rest.len().saturating_sub(end));
        let (b_mid, b_end) = b_rest.split_at(b_rest.len().saturating_sub(end));
        self.pairs(a_start, b_start, 0);
        self.middle(a_mid, b_mid, start);
        self.pairs(a_end, b_end, start.saturating_add(a_mid.len()));
    }

    fn pairs(&mut self, a: &[Item<'t>], b: &[Item<'t>], base: usize) {
        for (k, (x, y)) in a.iter().zip(b).enumerate() {
            self.pair(x, y, base.saturating_add(k));
        }
    }

    /// What lies between the start and the end that match: the children of each side are set in order by what they are ([`align`]), each pair is compared in full, the same
    /// children in another order are one [`Found::Order`], and what is matched by nothing is, between two anchors, set side by side by place (a replaced child is one difference) or
    /// is put in or taken out. A list longer than [`MAX_ALIGNED`] is set side by side by place, and counted.
    fn middle(&mut self, a: &[Item<'t>], b: &[Item<'t>], base: usize) {
        // Nothing to match: one side holds nothing (what the other holds is put in or taken out) or one child each (a replaced child, or a changed one, compared in full).
        match (a, b) {
            ([x], [y]) => self.pair(x, y, base),
            ([], rest) | (rest, []) => {
                for (k, item) in rest.iter().enumerate() {
                    self.alone(item, base.saturating_add(k));
                }
            }
            _ if a.len().max(b.len()) > MAX_ALIGNED => {
                Work::add(&mut self.work.canon_by_place, a.len().saturating_add(b.len()));
                self.by_place(a, b, base);
            }
            _ => self.aligned(a, b, base),
        }
    }

    /// The middle of two lists that are set side by side by what they are ([`Cmp::middle`]).
    fn aligned(&mut self, a: &[Item<'t>], b: &[Item<'t>], base: usize) {
        let (fa, fb) = (self.facets(a), self.facets(b));
        let aligned = align::align(&fa, &fb, !self.rules.identified_by.is_empty(), self.work);
        if aligned.crossed {
            self.record(Found::Order, None);
        }
        let place = Place { a, b, base, a_partner: &aligned.a_partner, b_matched: &aligned.b_matched };
        let (mut from_a, mut from_b) = (0usize, 0usize);
        for &(end_a, end_b) in &aligned.anchors {
            self.gap(&place, from_a..end_a, from_b..end_b);
            if let (Some(x), Some(y)) = (a.get(end_a), b.get(end_b)) {
                self.pair(x, y, base.saturating_add(end_a));
            }
            (from_a, from_b) = (end_a.saturating_add(1), end_b.saturating_add(1));
        }
        self.gap(&place, from_a..a.len(), from_b..b.len());
    }

    /// The children between two anchors: the ones that are matched by a pair that crosses another are compared with their match; the others, none of which a key matched, are set
    /// side by side by place, first with first, and what is left of one side is put in or taken out.
    fn gap(&mut self, place: &Place<'_, 't>, in_a: std::ops::Range<usize>, in_b: std::ops::Range<usize>) {
        let mut free_b = in_b.filter(|&j| !place.b_matched.get(j).copied().unwrap_or(true));
        for i in in_a {
            let Some(x) = place.a.get(i) else { continue };
            let partner = match place.a_partner.get(i).copied().flatten() {
                Some(j) => Some(j),
                None => free_b.next(),
            };
            match partner.and_then(|j| place.b.get(j)) {
                Some(y) => self.pair(x, y, place.base.saturating_add(i)),
                None => self.alone(x, place.base.saturating_add(i)),
            }
        }
        for j in free_b {
            if let Some(y) = place.b.get(j) {
                self.alone(y, place.base.saturating_add(j));
            }
        }
    }

    /// What the alignment needs to know of each child of `items`: what it holds, what it is called and, when the format says so, which thing it is.
    fn facets(&mut self, items: &[Item<'t>]) -> Vec<align::Facet> {
        let by = self.rules.identified_by;
        Work::add(&mut self.work.canon_steps, items.len().saturating_mul(by.len().saturating_add(1)));
        items
            .iter()
            .map(|item| match item {
                Item::El(c) => {
                    let mut name = Hash::new(b'N');
                    name.str(c.name.ns);
                    name.str(c.name.local);
                    let name = name.finish();
                    // Its name, and each attribute of the list it has, in the list's order (the attributes are sorted by name, so one is found by a search).
                    let mut identity = Hash::new(b'D');
                    identity.u64(name);
                    let mut told = false;
                    for (k, n) in by.iter().enumerate() {
                        let at = c.attrs.partition_point(|a| a.name < QName { ns: n.ns, local: n.local });
                        if let Some(attr) = c.attrs.get(at).filter(|a| a.name.is(n) && !a.quiet) {
                            identity.u64(k as u64);
                            attr.val.feed(&mut identity);
                            told = true;
                        }
                    }
                    align::Facet { content: c.hash, name, identity: told.then(|| identity.finish()) }
                }
                Item::Text(_, h) => align::Facet { content: *h, name: Hash::new(b'T').finish(), identity: None },
                Item::Pi(target, _, h) => {
                    let mut name = Hash::new(b'I');
                    name.str(target);
                    align::Facet { content: *h, name: name.finish(), identity: None }
                }
            })
            .collect()
    }

    /// The old reading, for a list past [`MAX_ALIGNED`]: set side by side by place, or one [`Found::Order`] when it is the same children in another order. Every pair is compared
    /// in full.
    fn by_place(&mut self, a: &[Item<'t>], b: &[Item<'t>], base: usize) {
        if a.len() == b.len() && !a.is_empty() && self.same_children(a, b) {
            self.record(Found::Order, None);
            return;
        }
        let n = a.len().min(b.len());
        let (a_pair, a_rest) = a.split_at(n);
        let (b_pair, b_rest) = b.split_at(n);
        self.pairs(a_pair, b_pair, base);
        for (k, x) in a_rest.iter().chain(b_rest).enumerate() {
            self.alone(x, base.saturating_add(n).saturating_add(k));
        }
    }

    /// Whether the two lists hold the same children, whatever their order (by hash: used only to name the difference).
    fn same_children(&mut self, a: &[Item<'t>], b: &[Item<'t>]) -> bool {
        let mut ha: Vec<u64> = a.iter().map(Item::hash).collect();
        let mut hb: Vec<u64> = b.iter().map(Item::hash).collect();
        let n = ha.len();
        Work::add(&mut self.work.canon_steps, n.saturating_mul(2).saturating_mul((usize::BITS - n.leading_zeros()) as usize));
        ha.sort_unstable();
        hb.sort_unstable();
        ha == hb
    }

    fn seg_of(item: &Item<'t>, index: usize) -> PathSeg<'t> {
        match item {
            Item::El(c) => PathSeg { local: c.name.local, mark: Mark::Item, index },
            Item::Text(..) => PathSeg { local: "#text", mark: Mark::Item, index },
            Item::Pi(..) => PathSeg { local: "#instruction", mark: Mark::Item, index },
        }
    }

    fn alone(&mut self, item: &Item<'t>, index: usize) {
        self.step();
        let found = match item {
            Item::El(_) => Found::Element,
            Item::Text(..) => Found::Text,
            Item::Pi(..) => Found::Instruction,
        };
        self.record(found, Some(Self::seg_of(item, index)));
    }

    fn pair(&mut self, x: &Item<'t>, y: &Item<'t>, index: usize) {
        self.step();
        let seg = Self::seg_of(x, index);
        match (x, y) {
            (Item::El(p), Item::El(q)) => self.element(p, q, seg),
            (Item::Text(p, _), Item::Text(q, _)) => {
                Work::add(&mut self.work.canon_bytes, p.len().min(q.len()));
                if p != q {
                    self.record(Found::Text, Some(seg));
                }
            }
            (Item::Pi(t1, d1, _), Item::Pi(t2, d2, _)) => {
                Work::add(&mut self.work.canon_bytes, d1.len().min(d2.len()));
                if t1 != t2 || d1 != d2 {
                    self.record(Found::Instruction, Some(seg));
                }
            }
            _ => self.record(Found::Element, Some(seg)),
        }
    }

    /// The elements of the first document of a namespace that counts as nothing when extra ([`Rules::ignored_when_extra`]) against the second's: each of the first's must have an equal one in
    /// the second (one difference for each that has none); the second's that the first has no equal of are no difference. Both lists are sorted by their hash and the elements of one hash
    /// are paired in order and compared in full, so the work is linear and a collision of the hash only reports a difference where there is none (never the reverse).
    fn quiet(&mut self, a: &[KeyedEl<'t>], b: &[KeyedEl<'t>]) {
        let sorted = |list: &[KeyedEl<'t>]| {
            let mut order: Vec<usize> = (0..list.len()).collect();
            order.sort_by_key(|&k| list.get(k).map_or(0, |e| e.el.hash));
            order
        };
        let (oa, ob) = (sorted(a), sorted(b));
        Work::add(&mut self.work.canon_steps, a.len().saturating_add(b.len()).saturating_add(1));
        let hash_of = |list: &[KeyedEl<'t>], k: usize| list.get(k).map_or(0, |e| e.el.hash);
        let mut j = 0usize;
        let mut previous: Option<u64> = None;
        let mut paired_in_run = 0usize;
        for (place, &k) in oa.iter().enumerate() {
            let Some(x) = a.get(k) else { continue };
            let hash = x.el.hash;
            if previous != Some(hash) {
                previous = Some(hash);
                paired_in_run = 0;
                // The first of the second's elements that is not before this hash.
                while ob.get(j).is_some_and(|&m| hash_of(b, m) < hash) {
                    j += 1;
                }
            }
            let partner = ob.get(j + paired_in_run).and_then(|&m| b.get(m)).filter(|y| y.el.hash == hash);
            paired_in_run += 1;
            let equal = partner.is_some_and(|y| {
                let mut found = Sink::default();
                let mut inner = Cmp { sink: &mut found, path: Vec::new(), work: &mut *self.work, rules: self.rules };
                inner.element(&x.el, &y.el, PathSeg { local: x.el.name.local, mark: Mark::Item, index: 0 });
                found.count == 0
            });
            if !equal {
                self.record(Found::Element, Some(PathSeg { local: x.el.name.local, mark: Mark::Item, index: place }));
            }
        }
    }

    /// The keyed children, both sorted: merged, so that a key on one side only is one difference and a key on both is compared in full.
    fn keyed(&mut self, a: &[KeyedEl<'t>], b: &[KeyedEl<'t>]) {
        // The elements that count as nothing when extra sort last: they are compared apart.
        let (a, a_quiet) = a.split_at(a.partition_point(|k| k.class != QUIET));
        let (b, b_quiet) = b.split_at(b.partition_point(|k| k.class != QUIET));
        if !a_quiet.is_empty() {
            self.quiet(a_quiet, b_quiet);
        }
        let (mut i, mut j) = (0, 0);
        loop {
            self.step();
            let seg = |k: &KeyedEl<'t>, index: usize| PathSeg { local: k.el.name.local, mark: Mark::Keyed, index };
            match (a.get(i), b.get(j)) {
                (None, None) => break,
                (Some(x), None) => {
                    self.record(Found::Element, Some(seg(x, i)));
                    i += 1;
                }
                (None, Some(y)) => {
                    self.record(Found::Element, Some(seg(y, j)));
                    j += 1;
                }
                (Some(x), Some(y)) => {
                    Work::add(&mut self.work.canon_bytes, x.key_bytes.min(y.key_bytes));
                    match x.class.cmp(&y.class).then_with(|| x.key.cmp(&y.key)) {
                        Ordering::Less => {
                            self.record(Found::Element, Some(seg(x, i)));
                            i += 1;
                        }
                        Ordering::Greater => {
                            self.record(Found::Element, Some(seg(y, j)));
                            j += 1;
                        }
                        Ordering::Equal => {
                            self.element(&x.el, &y.el, seg(x, i));
                            i += 1;
                            j += 1;
                        }
                    }
                }
            }
        }
    }
}

fn render(path: &[PathSeg<'_>], tail: Option<PathSeg<'_>>) -> String {
    let mut out = String::new();
    for seg in path.iter().copied().chain(tail) {
        if out.len() >= MAX_PATH_BYTES {
            break;
        }
        out.push('/');
        if matches!(seg.mark, Mark::Attr) {
            out.push('@');
        }
        out.extend(seg.local.chars().take(MAX_NAME_IN_PATH));
        match seg.mark {
            Mark::Item => out.push_str(&format!("[{}]", seg.index)),
            Mark::Keyed => out.push_str(&format!("#{}", seg.index)),
            Mark::Attr => {}
        }
    }
    // A path that ran past the cap, or stopped at it, ends in `/...`, and is never longer than the cap.
    if out.len() >= MAX_PATH_BYTES {
        out.truncate(out.floor_char_boundary(MAX_PATH_BYTES - 4));
        out.push_str("/...");
    }
    out
}
