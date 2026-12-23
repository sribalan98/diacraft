//! Where the shapes of a page are while Auto Align places them, so that it can ask whether a shape would come to lie on another.
//!
//! The boxes are in the squares of a grid, so a question looks at the shapes near it and not at the page. A box over more than [`MAX_SQUARES`] squares is in a list every question looks at.
//! **The work is bounded**: a call looks at [`MAX_LOOKS`] boxes in all, and past them every question is answered with no.

use std::collections::HashMap;

use diacraft_sort::SharedSort as _;

use super::super::turn::{Rect, overlap};

/// The most squares of the grid one box is put in.
const MAX_SQUARES: i64 = 16;

/// The most boxes one call looks at.
pub(super) const MAX_LOOKS: usize = 1_000_000;

/// The boxes of a page: where each was before the command and where it is now.
pub(super) struct Spots {
    was: Vec<Rect>,
    now: Vec<Rect>,
    /// The side of a square.
    side: f64,
    /// The boxes in each square. A box that went stays in its old squares, where a look finds that it is not there.
    squares: HashMap<(i64, i64), Vec<usize>>,
    large: Vec<usize>,
    /// How many boxes were looked at.
    pub looks: usize,
}

impl Spots {
    /// The boxes `at`, each known by its place in the list.
    pub(super) fn new(at: Vec<Rect>) -> Spots {
        let mut sizes: Vec<f64> = at.iter().map(|b| (b.2 - b.0).max(b.3 - b.1)).filter(|size| size.is_finite() && *size > 0.0).collect();
        sizes.shared_sort_by(f64::total_cmp);
        let side = 2.0 * sizes.get(sizes.len() / 2).copied().unwrap_or(1.0);
        let mut spots = Spots { was: at.clone(), now: at.clone(), side, squares: HashMap::new(), large: Vec::new(), looks: 0 };
        for (i, b) in at.into_iter().enumerate() {
            spots.put(i, b);
        }
        spots
    }

    /// The squares box `b` covers, as the first and the last along x and along y; `None` for a box over too many of them, or at a place that is no square.
    #[expect(clippy::cast_possible_truncation, reason = "the square is floored and its magnitude is kept below 4.5e15, a whole number i64 holds")]
    fn squares_of(&self, b: Rect) -> Option<(i64, i64, i64, i64)> {
        // Past 2^52 squares from the origin a square has no neighbour in a 64-bit number.
        let square = |v: f64| Some((v / self.side).floor()).filter(|n| n.abs() < 4.5e15).map(|n| n as i64);
        let (x0, y0, x1, y1) = (square(b.0)?, square(b.1)?, square(b.2)?, square(b.3)?);
        let count = (x1 - x0 + 1).checked_mul(y1 - y0 + 1)?;
        (count <= MAX_SQUARES).then_some((x0, y0, x1, y1))
    }

    fn put(&mut self, i: usize, b: Rect) {
        match self.squares_of(b) {
            Some((x0, y0, x1, y1)) => {
                for x in x0..=x1 {
                    for y in y0..=y1 {
                        self.squares.entry((x, y)).or_default().push(i);
                    }
                }
            }
            None => self.large.push(i),
        }
    }

    /// Box `i` goes to `b`.
    pub(super) fn go(&mut self, i: usize, b: Rect) {
        let Some(now) = self.now.get_mut(i).filter(|now| **now != b) else { return };
        *now = b;
        self.put(i, b);
    }

    /// Whether box `i` at `b` would lie on a box it did not lie on before the command, those `with` it left out.
    pub(super) fn comes_to_lie(&mut self, i: usize, b: Rect, with: impl Fn(usize) -> bool) -> bool {
        let Some(&was) = self.was.get(i) else { return false };
        let mut looks = self.looks;
        let mut lies_on = |boxes: &mut dyn Iterator<Item = usize>| {
            for k in boxes {
                if looks >= MAX_LOOKS {
                    return false;
                }
                looks += 1;
                let (Some(&now), Some(&before)) = (self.now.get(k), self.was.get(k)) else { continue };
                if k != i && overlap(b, now) && !overlap(was, before) && !with(k) {
                    return true;
                }
            }
            false
        };
        let found = match self.squares_of(b) {
            None => lies_on(&mut (0..self.now.len())),
            Some((x0, y0, x1, y1)) => {
                let near = |x: i64, y: i64| self.squares.get(&(x, y)).into_iter().flatten().copied();
                lies_on(&mut self.large.iter().copied()) || (x0..=x1).any(|x| (y0..=y1).any(|y| lies_on(&mut near(x, y))))
            }
        };
        self.looks = looks;
        found
    }
}
