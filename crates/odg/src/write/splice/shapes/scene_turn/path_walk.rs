//! Where a path has got to, and the points that bound it so far.

/// Where a path has got to, and the points that bound it so far.
#[derive(Default)]
pub(super) struct PathWalk {
    pub(super) out: Vec<(f64, f64)>,
    pub(super) cur: (f64, f64),
    pub(super) start: (f64, f64),
}

impl PathWalk {
    /// One segment: the command `c` (an upper-case one is absolute) with its numbers.
    pub(super) fn segment(&mut self, c: char, args: &[f64]) {
        let rel = c.is_ascii_lowercase();
        let from = self.cur;
        let at = |k: usize| {
            let (x, y) = (args.get(k).copied().unwrap_or(0.0), args.get(k + 1).copied().unwrap_or(0.0));
            if rel { (from.0 + x, from.1 + y) } else { (x, y) }
        };
        let first = args.first().copied().unwrap_or(0.0);
        match c.to_ascii_uppercase() {
            'M' => {
                self.cur = at(0);
                self.start = self.cur;
                self.out.push(self.cur);
            }
            'L' => {
                self.cur = at(0);
                self.out.push(self.cur);
            }
            'H' => {
                self.cur = (if rel { from.0 + first } else { first }, from.1);
                self.out.push(self.cur);
            }
            'V' => {
                self.cur = (from.0, if rel { from.1 + first } else { first });
                self.out.push(self.cur);
            }
            'Q' => {
                quad_points([from, at(0), at(2)], &mut self.out);
                self.cur = at(2);
            }
            _ => {
                cubic_points([from, at(0), at(2), at(4)], &mut self.out);
                self.cur = at(4);
            }
        }
    }
}

/// The values of a cubic Bezier (one axis) where its derivative is 0, inside (0, 1).
fn bezier_turns(p: [f64; 4]) -> Vec<f64> {
    let a = -p[0] + 3.0 * p[1] - 3.0 * p[2] + p[3];
    let b = 2.0 * (p[0] - 2.0 * p[1] + p[2]);
    let c = p[1] - p[0];
    let mut roots = Vec::new();
    if a.abs() < 1e-12 {
        if b.abs() > 1e-12 {
            roots.push(-c / b);
        }
    } else {
        let disc = b * b - 4.0 * a * c;
        if disc >= 0.0 {
            let root = disc.sqrt();
            roots.push((-b + root) / (2.0 * a));
            roots.push((-b - root) / (2.0 * a));
        }
    }
    roots.into_iter().filter(|t| *t > 0.0 && *t < 1.0).collect()
}

fn cubic_at(p: [(f64, f64); 4], t: f64) -> (f64, f64) {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    (p.iter().zip(w).map(|(q, k)| q.0 * k).sum(), p.iter().zip(w).map(|(q, k)| q.1 * k).sum())
}

/// A cubic curve's true extent: its end and the points where its x or y turns.
fn cubic_points(p: [(f64, f64); 4], out: &mut Vec<(f64, f64)>) {
    for t in bezier_turns(p.map(|q| q.0)).into_iter().chain(bezier_turns(p.map(|q| q.1))) {
        out.push(cubic_at(p, t));
    }
    out.push(p[3]);
}

/// A quadratic curve's true extent, as the cubic that has the same shape.
fn quad_points(p: [(f64, f64); 3], out: &mut Vec<(f64, f64)>) {
    let lift = |a: (f64, f64), b: (f64, f64)| (a.0 + 2.0 / 3.0 * (b.0 - a.0), a.1 + 2.0 / 3.0 * (b.1 - a.1));
    cubic_points([p[0], lift(p[0], p[1]), lift(p[2], p[1]), p[2]], out);
}
