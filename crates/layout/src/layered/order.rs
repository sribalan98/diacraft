//! The order of the points in each layer.

use super::{Layers, Skeleton};

/// The order of the points in each layer.
pub(super) struct Order {
    /// Every point, layer by layer, each layer in its order.
    pub(super) lay: Vec<u32>,
    /// Where each layer starts in `lay`.
    pub(super) start: Vec<usize>,
    /// The place of each point in its layer.
    pos: Vec<u32>,
    scratch: Vec<(f64, u32, u32)>,
    slots: Vec<u32>,
}

impl Order {
    /// The layers in the order their points are across now.
    #[expect(clippy::cast_possible_truncation, reason = "a flowchart has at most MAX_NODES shapes and MAX_DUMMIES stand-ins")]
    pub(super) fn new(sk: &Skeleton) -> Order {
        let nv = sk.layer.len();
        let mut lay: Vec<u32> = (0..nv as u32).collect();
        lay.sort_by(|&a, &b| sk.layer[a as usize].cmp(&sk.layer[b as usize]).then(sk.c0[a as usize].total_cmp(&sk.c0[b as usize])).then(a.cmp(&b)));
        let mut start = vec![0_usize; sk.layers + 1];
        for &l in &sk.layer {
            start[l as usize + 1] += 1;
        }
        for i in 0..sk.layers {
            start[i + 1] += start[i];
        }
        let mut order = Order { lay, start, pos: vec![0; nv], scratch: Vec::new(), slots: Vec::new() };
        order.number();
        order
    }

    /// The place of each point in its layer, from the lists.
    #[expect(clippy::cast_possible_truncation, reason = "a flowchart has at most MAX_NODES shapes and MAX_DUMMIES stand-ins")]
    fn number(&mut self) {
        for w in self.start.windows(2) {
            for (slot, &v) in self.lay[w[0]..w[1]].iter().enumerate() {
                self.pos[v as usize] = slot as u32;
            }
        }
    }

    /// The sweeps: each down the layers and up them, the order kept for the fewest crossings. It stops after two sweeps that gain nothing, or at none.
    pub(super) fn sweep(&mut self, sk: &Skeleton, rounds: usize) {
        let mut tree = Vec::new();
        let mut best = self.crossings(sk, &mut tree);
        let mut best_lay = self.lay.clone();
        let mut stalled = 0;
        for _ in 0..rounds {
            if best == 0 || stalled >= 2 {
                break;
            }
            for l in 1..sk.layers {
                self.arrange(sk, l, true);
            }
            for l in (0..sk.layers.saturating_sub(1)).rev() {
                self.arrange(sk, l, false);
            }
            let now = self.crossings(sk, &mut tree);
            if now < best {
                (best, stalled) = (now, 0);
                best_lay.clone_from(&self.lay);
            } else {
                stalled += 1;
            }
        }
        self.lay = best_lay;
        self.number();
    }

    /// Layer `l` put in the order of the mean places of its points' neighbours in the layer above (`above`) or below. A point with no such neighbour keeps its place.
    #[expect(clippy::cast_possible_truncation, reason = "a flowchart has at most MAX_NODES shapes and MAX_DUMMIES stand-ins")]
    fn arrange(&mut self, sk: &Skeleton, l: usize, above: bool) {
        let (a, b) = (self.start[l], self.start[l + 1]);
        self.scratch.clear();
        self.slots.clear();
        self.slots.resize(b - a, u32::MAX);
        let rows = if above { &sk.up } else { &sk.down };
        for (slot, &v) in self.lay[a..b].iter().enumerate() {
            let (mut sum, mut count) = (0.0, 0_u32);
            for &id in rows.row(v as usize) {
                let link = sk.links[id as usize];
                sum += f64::from(self.pos[(if above { link.0 } else { link.1 }) as usize]);
                count += 1;
            }
            if count == 0 {
                self.slots[slot] = v;
            } else {
                self.scratch.push((sum / f64::from(count), slot as u32, v));
            }
        }
        self.scratch.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
        let mut moving = self.scratch.iter();
        for (slot, taken) in self.slots.iter_mut().enumerate() {
            if *taken == u32::MAX
                && let Some(m) = moving.next()
            {
                *taken = m.2;
            }
            if let Some(&v) = self.lay.get(a + slot).filter(|_| *taken == u32::MAX) {
                // Cannot happen (as many points move as have a slot to move to); the point keeps the place it had.
                *taken = v;
            }
            self.lay[a + slot] = *taken;
            self.pos[*taken as usize] = slot as u32;
        }
    }

    /// The shapes of every layer in their order, the stand-ins left out.
    pub(super) fn shapes(&self, real: usize) -> Layers {
        let mut shapes = Layers { lay: Vec::with_capacity(real), start: vec![0] };
        for w in self.start.windows(2) {
            shapes.lay.extend(self.lay[w[0]..w[1]].iter().copied().filter(|&v| (v as usize) < real));
            shapes.start.push(shapes.lay.len());
        }
        shapes
    }

    /// How many pairs of links between neighbouring layers cross: each pair counted with a tree of the places in the lower layer (a link crosses the ones before it
    /// that end further along).
    fn crossings(&self, sk: &Skeleton, tree: &mut Vec<u32>) -> u64 {
        let mut total = 0_u64;
        let mut ends: Vec<u32> = Vec::new();
        for l in 0..sk.layers.saturating_sub(1) {
            let width = self.start[l + 2] - self.start[l + 1];
            tree.clear();
            tree.resize(width + 1, 0);
            let mut inserted = 0_u64;
            for &u in &self.lay[self.start[l]..self.start[l + 1]] {
                ends.clear();
                ends.extend(sk.down.row(u as usize).iter().map(|&id| self.pos[sk.links[id as usize].1 as usize]));
                ends.sort_unstable();
                for &p in &ends {
                    total += inserted - u64::from(prefix(tree, p as usize + 1));
                }
                for &p in &ends {
                    add(tree, p as usize + 1);
                    inserted += 1;
                }
            }
        }
        total
    }
}

/// How many were added at places `1..=i` of the tree.
fn prefix(tree: &[u32], mut i: usize) -> u32 {
    let mut sum = 0;
    while i > 0 {
        sum += tree.get(i).copied().unwrap_or(0);
        i &= i - 1;
    }
    sum
}

/// Adds one at place `i` of the tree.
fn add(tree: &mut [u32], mut i: usize) {
    while i < tree.len() {
        tree[i] += 1;
        i += i & i.wrapping_neg();
    }
}
