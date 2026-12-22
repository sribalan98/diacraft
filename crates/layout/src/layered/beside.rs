//! The stand-ins of the connectors that pass a layer, set in the room round its shapes once the shapes are placed.
//!
//! A connector that skips a layer takes no room in it: the shapes are set across by their own connectors, and each stand-in then goes where its order puts it, between
//! two shapes of its layer or beside them. Those of a gap with no room for them go to the nearer side, where there is room for any number. No shape moves.

use super::{Order, Skeleton, separation};
use crate::place::place_between;

/// How far from fitting a gap is still fitting it: two shapes a space apart leave exactly none over for one stand-in.
const SLACK: f64 = 1.0e-9;

/// The vectors one layer's placing uses, kept between layers.
#[derive(Default)]
struct Row {
    /// The shapes of the layer, in their order.
    shapes: Vec<u32>,
    /// Each stand-in with the gap it lies in (gap `g` is before shape `g`, the last one past every shape), in the order of the layer.
    points: Vec<(usize, u32)>,
    want: Vec<f64>,
    weight: Vec<f64>,
    sep: Vec<f64>,
    out: Vec<f64>,
}

impl Row {
    /// The stand-ins of layer `l` moved as near as the gaps allow to their neighbours in the layer above (`above`) or below.
    fn settle(&mut self, sk: &Skeleton, order: &Order, (l, above): (usize, bool), gap: f64, x: &mut [f64]) {
        self.read(sk, order, l);
        if self.points.is_empty() {
            return;
        }
        self.send_aside(sk, gap, x);
        let mut at = 0;
        while let Some(&(slot, _)) = self.points.get(at) {
            let end = at + self.points.iter().skip(at).take_while(|point| point.0 == slot).count();
            self.place(sk, (slot, at..end), above, gap, x);
            at = end;
        }
    }

    /// The shapes of layer `l`, and its stand-ins with the gaps their order puts them in.
    fn read(&mut self, sk: &Skeleton, order: &Order, l: usize) {
        self.shapes.clear();
        self.points.clear();
        let (Some(&a), Some(&b)) = (order.start.get(l), order.start.get(l + 1)) else { return };
        for &v in order.lay.get(a..b).unwrap_or_default() {
            if (v as usize) < sk.real {
                self.shapes.push(v);
            } else {
                self.points.push((self.shapes.len(), v));
            }
        }
    }

    /// Where the middle of the first stand-in and of the last may be at the least and the most in gap `slot`, for the stand-ins from `first` to `last`.
    fn room(&self, sk: &Skeleton, slot: usize, (first, last): (u32, u32), gap: f64, x: &[f64]) -> (f64, f64) {
        let left = slot.checked_sub(1).and_then(|at| self.shapes.get(at));
        let low = left.map_or(f64::NEG_INFINITY, |&shape| x[shape as usize] + separation(sk, shape, first, gap));
        let high = self.shapes.get(slot).map_or(f64::INFINITY, |&shape| x[shape as usize] - separation(sk, last, shape, gap));
        (low, high)
    }

    /// The stand-ins of a gap between two shapes that has no room for them all go to the nearer side of the layer.
    fn send_aside(&mut self, sk: &Skeleton, gap: f64, x: &[f64]) {
        let shapes = self.shapes.len();
        let mut at = 0;
        while let Some(&(slot, first)) = self.points.get(at) {
            let end = at + self.points.iter().skip(at).take_while(|point| point.0 == slot).count();
            if slot > 0 && slot < shapes {
                let group = self.points.get(at..end).unwrap_or_default();
                let last = group.last().map_or(first, |point| point.1);
                let between: f64 = group.windows(2).map(|pair| separation(sk, pair[0].1, pair[1].1, gap)).sum();
                let (low, high) = self.room(sk, slot, (first, last), gap, x);
                if low + between > high + SLACK {
                    let side = if slot * 2 <= shapes { 0 } else { shapes };
                    self.points.iter_mut().skip(at).take(end - at).for_each(|point| point.0 = side);
                }
            }
            at = end;
        }
        // Those sent to a side keep their order among themselves and with those there before them.
        self.points.sort_by_key(|point| point.0);
    }

    /// The stand-ins `range` of gap `slot` placed as near as the gap allows to their neighbour in the layer above (`above`) or below.
    fn place(&mut self, sk: &Skeleton, (slot, range): (usize, std::ops::Range<usize>), above: bool, gap: f64, x: &mut [f64]) {
        let group = self.points.get(range).unwrap_or_default();
        let (Some(&(_, first)), Some(&(_, last))) = (group.first(), group.last()) else { return };
        let rows = if above { &sk.up } else { &sk.down };
        self.want.clear();
        self.weight.clear();
        self.sep.clear();
        for (i, &(_, v)) in group.iter().enumerate() {
            let link = rows.row(v as usize).first().map(|&id| sk.links[id as usize]);
            let (want, weight) = match link {
                Some(link) => (x[(if above { link.0 } else { link.1 }) as usize], link.2),
                None => (x[v as usize], 1.0e-3),
            };
            self.want.push(want);
            self.weight.push(weight);
            if let Some(&(_, before)) = i.checked_sub(1).and_then(|at| group.get(at)) {
                self.sep.push(separation(sk, before, v, gap));
            }
        }
        self.out.clear();
        self.out.resize(group.len(), 0.0);
        let room = self.room(sk, slot, (first, last), gap, x);
        place_between(&self.want, &self.weight, &self.sep, room, &mut self.out);
        for (&(_, v), &p) in group.iter().zip(&self.out) {
            x[v as usize] = p;
        }
    }
}

/// Moves the stand-ins of every layer into place, in turn down and up the layers as the shapes were, `rounds` times, then down once more. `x` holds the shapes' places, which stay.
pub(super) fn stand_ins(sk: &Skeleton, order: &Order, gap: f64, rounds: usize, x: &mut [f64]) {
    if sk.layer.len() == sk.real {
        return;
    }
    let mut row = Row::default();
    for _ in 0..rounds {
        for l in 1..sk.layers {
            row.settle(sk, order, (l, true), gap, x);
        }
        for l in (0..sk.layers.saturating_sub(1)).rev() {
            row.settle(sk, order, (l, false), gap, x);
        }
    }
    for l in 1..sk.layers {
        row.settle(sk, order, (l, true), gap, x);
    }
}
