//! A figure of the stencil language.

use super::{Command, P};

/// The most rows an `arc` is drawn as: two pieces of two lines, when it goes more than three quarters of the way round and its axes are past [`MOST_RATIO`](crate::model::figures::stencil::MOST_RATIO).
pub(crate) const ARC_ROWS: u32 = 4;

/// A figure of the stencil language.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Figure {
    Path(Vec<Command>),
    Rect { x: f64, y: f64, w: f64, h: f64 },
    Round { x: f64, y: f64, w: f64, h: f64, share: f64 },
    Ellipse { x: f64, y: f64, w: f64, h: f64 },
}

impl Figure {
    /// The most rows the figure can make.
    pub(super) fn rows(&self) -> usize {
        match self {
            Figure::Path(commands) => commands.iter().fold(0usize, |n, c| {
                n.saturating_add(match c {
                    Command::Arc { .. } => ARC_ROWS as usize,
                    Command::Move(_) | Command::Line(_) | Command::Quad(..) | Command::Curve(..) | Command::Close => 1,
                })
            }),
            Figure::Rect { .. } => 5,
            Figure::Round { .. } => 9,
            Figure::Ellipse { .. } => 1,
        }
    }

    /// The rows the figure surely makes: no more than [`Figure::rows`], for the check of the model's budget before they are made.
    pub(super) fn least_rows(&self) -> usize {
        let Figure::Path(commands) = self else { return self.rows() };
        // The pen and the start of the subpath, as `path_rows` keeps them: before the first `move` nothing is drawn.
        let mut pen: Option<(P, P)> = None;
        commands.iter().fold(0usize, |n, command| {
            if let Command::Move(p) = *command {
                pen = Some((p, p));
                return n.saturating_add(1);
            }
            let Some((at, start)) = pen else { return n };
            let (to, rows) = match *command {
                Command::Move(p) | Command::Line(p) | Command::Quad(_, p) | Command::Curve(_, _, p) => (p, 1),
                // An arc to where the pen is draws nothing; any other is one row at least.
                Command::Arc { to, .. } => (to, usize::from(to != at)),
                Command::Close => (start, 1),
            };
            pen = Some((to, start));
            n.saturating_add(rows)
        })
    }

    /// The commands the figure holds, for what is kept of a page.
    pub(super) fn held(&self) -> usize {
        match self {
            Figure::Path(commands) => commands.len().saturating_add(1),
            _ => 1,
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/mxfile/src/model/figures/stencil/figure/kani_k7.rs"]
mod kani_k7;
