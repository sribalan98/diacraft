//! The vectors one layer's placing uses, kept between layers.

use super::{Skeleton, separation};
use crate::place::place_row;

/// The vectors one layer's placing uses, kept between layers.
#[derive(Default)]
pub(super) struct Row {
    pub(super) want: Vec<f64>,
    pub(super) weight: Vec<f64>,
    pub(super) sep: Vec<f64>,
    pub(super) out: Vec<f64>,
}

impl Row {
    /// The shapes `members` of one layer moved as near as the order and the spaces allow to the mean place of their neighbours in the layer above (`above`) or below.
    pub(super) fn relax(&mut self, sk: &Skeleton, members: &[u32], above: bool, gap: f64, x: &mut [f64]) {
        self.want.clear();
        self.weight.clear();
        self.sep.clear();
        let rows = if above { &sk.up } else { &sk.down };
        for (i, &v) in members.iter().enumerate() {
            let (mut pull, mut sum) = (0.0, 0.0);
            for &id in rows.row(v as usize) {
                let link = sk.links[id as usize];
                let other = if above { link.0 } else { link.1 } as usize;
                if other < sk.real {
                    pull += link.2;
                    sum += link.2 * x[other];
                }
            }
            if pull > 0.0 {
                self.want.push(sum / pull);
                self.weight.push(pull);
            } else {
                self.want.push(x[v as usize]);
                self.weight.push(1.0e-3);
            }
            if i > 0 {
                self.sep.push(separation(sk, members[i - 1], v, gap));
            }
        }
        self.out.clear();
        self.out.resize(members.len(), 0.0);
        place_row(&self.want, &self.weight, &self.sep, &mut self.out);
        for (&v, &p) in members.iter().zip(&self.out) {
            x[v as usize] = p;
        }
    }
}
