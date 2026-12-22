//! The obstacles of a page, in buckets.

use std::collections::BTreeMap;

use crate::geom::{Point, Rect};
use crate::work::Work;

use super::index::Index;
use super::{MAX_QUERY_VISITS, cell_for};

/// A box a route goes round, with what may pass through it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub id: u32,
    pub rect: Rect,
    /// Level legs may run through it (`ShapePermeableX`).
    pub pass_level: bool,
    /// Upright legs may run through it (`ShapePermeableY`).
    pub pass_upright: bool,
}

/// What a query found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    /// The obstacles whose box meets the window, by `id`.
    pub hits: Vec<Obstacle>,
    /// The query was cut (the visits or the work ran out): there may be more.
    pub cut: bool,
}

/// The obstacles of a page, in buckets.
#[derive(Clone, Debug)]
pub struct Obstacles {
    slots: Vec<Option<Obstacle>>,
    free: Vec<u32>,
    by_id: BTreeMap<u32, u32>,
    index: Index,
    rejected: usize,
    built_for: usize,
}

impl Obstacles {
    /// The obstacles of `list`, bucketed. A box that is not finite, lies beyond the limit or has no area is left out and counted ([`Obstacles::rejected`]); a repeated `id`
    /// keeps its first box.
    pub fn new(list: Vec<Obstacle>) -> Obstacles {
        let mut me = Obstacles { slots: Vec::new(), free: Vec::new(), by_id: BTreeMap::new(), index: Index::new(1.0), rejected: 0, built_for: 0 };
        for o in list {
            match kept(&o) {
                Some(k) if !me.by_id.contains_key(&k.id) => {
                    let Ok(slot) = u32::try_from(me.slots.len()) else {
                        me.rejected += 1;
                        continue;
                    };
                    me.by_id.insert(k.id, slot);
                    me.slots.push(Some(k));
                }
                _ => me.rejected += 1,
            }
        }
        me.rebuild();
        me
    }

    fn rebuild(&mut self) {
        let sides: Vec<f64> = self.slots.iter().flatten().map(|o| o.rect.width().max(o.rect.height())).collect();
        self.index = Index::new(cell_for(sides));
        for (slot, o) in self.slots.iter().enumerate() {
            if let (Some(o), Ok(slot)) = (o, u32::try_from(slot)) {
                self.index.insert(slot, &o.rect);
            }
        }
        self.built_for = self.by_id.len();
    }

    /// How many boxes were left out.
    pub fn rejected(&self) -> usize {
        self.rejected
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// The obstacle with this `id`.
    pub fn get(&self, id: u32) -> Option<&Obstacle> {
        self.by_id.get(&id).and_then(|s| self.slots.get(*s as usize)).and_then(|o| o.as_ref())
    }

    /// Puts `new` in the place of the obstacle `id` (taking it out when `None`). A box that is no obstacle takes the old one out and is counted.
    pub fn replace(&mut self, id: u32, new: Option<Obstacle>) {
        if let Some(slot) = self.by_id.remove(&id) {
            if let Some(Some(old)) = self.slots.get_mut(slot as usize).map(Option::take) {
                self.index.remove(slot, &old.rect);
            }
            self.free.push(slot);
        }
        if let Some(o) = new {
            match kept(&Obstacle { id, ..o }) {
                Some(k) => {
                    let slot = match self.free.pop() {
                        Some(s) => s,
                        None => match u32::try_from(self.slots.len()) {
                            Ok(s) => {
                                self.slots.push(None);
                                s
                            }
                            Err(_) => {
                                self.rejected += 1;
                                return;
                            }
                        },
                    };
                    if let Some(place) = self.slots.get_mut(slot as usize) {
                        *place = Some(k);
                        self.by_id.insert(id, slot);
                        self.index.insert(slot, &k.rect);
                    }
                }
                None => self.rejected += 1,
            }
        }
        let n = self.by_id.len();
        if n > self.built_for.saturating_mul(4).saturating_add(64) || (self.built_for > 64 && n.saturating_mul(4) < self.built_for) {
            self.compact();
        }
    }

    /// Closes the gaps the replaced slots left and fits the buckets to what is there now.
    fn compact(&mut self) {
        let live: Vec<Obstacle> = self.slots.iter().flatten().copied().collect();
        self.slots = live.into_iter().map(Some).collect();
        self.free.clear();
        self.by_id = self.slots.iter().enumerate().filter_map(|(i, o)| Some((o.as_ref()?.id, u32::try_from(i).ok()?))).collect();
        self.rebuild();
    }

    /// The obstacles whose box meets `window`, by `id`, every visit charged to `work`.
    pub fn query(&self, window: &Rect, work: &mut Work) -> Query {
        let mut hits = Vec::new();
        let cut = self.query_into(window, work, &mut hits);
        Query { hits, cut }
    }

    /// [`Obstacles::query`] into a vector the caller keeps, which it empties first. `true` when the query was cut.
    pub(crate) fn query_into(&self, window: &Rect, work: &mut Work, hits: &mut Vec<Obstacle>) -> bool {
        self.query_capped(window, work, hits, MAX_QUERY_VISITS)
    }

    /// [`Obstacles::query_into`] with a visit cap of the caller's (the search's area query reads a whole area, and has a larger one).
    pub(crate) fn query_capped(&self, window: &Rect, work: &mut Work, hits: &mut Vec<Obstacle>, cap: usize) -> bool {
        let mut slots = Vec::new();
        let cut = self.index.gather(window, work, &mut slots, cap);
        hits.clear();
        for slot in slots {
            if let Some(Some(o)) = self.slots.get(slot as usize)
                && o.rect.meets(window)
            {
                hits.push(*o);
            }
        }
        hits.sort_by_key(|o| o.id);
        cut
    }
}

/// The obstacle as it is kept, or `None` for a box that is no obstacle (not finite, beyond the limit, or of no area).
fn kept(o: &Obstacle) -> Option<Obstacle> {
    let rect = Rect::of(Point::new(o.rect.x0, o.rect.y0), Point::new(o.rect.x1, o.rect.y1));
    let ok = rect.is_ok()
        && rect.width() > 0.0
        && rect.height() > 0.0
        && o.rect.x0.is_finite()
        && o.rect.y0.is_finite()
        && o.rect.x1.is_finite()
        && o.rect.y1.is_finite();
    ok.then_some(Obstacle { rect, ..*o })
}
