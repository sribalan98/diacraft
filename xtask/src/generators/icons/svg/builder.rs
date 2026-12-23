//! The runs read so far, within the budgets, and whether a close ended each.

use super::{Run, ViewBox};
use crate::generators::icons::svg::pt::Pt;
use crate::generators::icons::svg::seg::Seg;

/// The most runs (subpaths that draw something) of one icon: the engine's cap on the `Geometry` sections of a master.
pub const MAX_RUNS: usize = 64;

/// The most rows of one icon, a run's first point counted with its segments: the engine's cap on the rows of a master.
pub const MAX_ROWS: usize = 1_024;

/// How far outside the view box a point or a control point may be, as a share of the side.
pub const MARGIN: f64 = 0.5;

/// The runs read so far, within the budgets, and whether a close ended each.
#[derive(Default)]
pub(super) struct Builder {
    pub(super) runs: Vec<Run>,
    pub(super) closed: Vec<bool>,
    rows: usize,
}

impl Builder {
    /// Takes a finished run, when it draws something.
    pub(super) fn push(&mut self, run: Run, closed: bool) -> Result<(), String> {
        if self.runs.len() >= MAX_RUNS {
            return Err(format!("too many runs: an icon holds at most {MAX_RUNS}"));
        }
        self.runs.push(run);
        self.closed.push(closed);
        Ok(())
    }

    /// Counts one more row.
    pub(super) fn row(&mut self) -> Result<(), String> {
        self.rows += 1;
        if self.rows > MAX_ROWS {
            return Err(format!("too many rows: an icon holds at most {MAX_ROWS}"));
        }
        Ok(())
    }

    /// The runs as shares of the view box, y up; a point far outside it is refused.
    pub(super) fn finish(self, view: ViewBox) -> Result<Vec<Run>, String> {
        if self.runs.is_empty() {
            return Err("there is no geometry to import".to_owned());
        }
        let share = |p: Pt| -> Result<Pt, String> {
            let shared = Pt::new((p.x - view.x) / view.width, 1.0 - (p.y - view.y) / view.height);
            let inside = |v: f64| v.is_finite() && (-MARGIN..=1.0 + MARGIN).contains(&v);
            if inside(shared.x) && inside(shared.y) { Ok(shared) } else { Err("a point is far outside the view box".to_owned()) }
        };
        self.runs
            .into_iter()
            .map(|run| {
                let segs = run
                    .segs
                    .into_iter()
                    .map(|seg| {
                        Ok(match seg {
                            Seg::Line(p) => Seg::Line(share(p)?),
                            Seg::Quad(a, p) => Seg::Quad(share(a)?, share(p)?),
                            Seg::Cubic(a, b, p) => Seg::Cubic(share(a)?, share(b)?, share(p)?),
                        })
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                Ok(Run { start: share(run.start)?, segs })
            })
            .collect()
    }
}
