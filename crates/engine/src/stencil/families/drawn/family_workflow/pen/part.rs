//! One `Geometry` section: a closed filled path, or strokes.

use super::{At, Look, Step};

/// One `Geometry` section: a closed filled path, or strokes.
#[derive(Clone, Debug)]
pub(in crate::stencil) struct Part {
    pub look: Look,
    pub steps: Vec<Step>,
}

impl Part {
    /// Whether the part fills (a stroke does not).
    pub(in crate::stencil) fn fills(&self) -> bool {
        self.look.fill.is_some()
    }

    /// The least and the greatest places of the part's steps: `((left, bottom), (right, top))`, an arc counted by its ends and the place it passes.
    pub(in crate::stencil) fn bounds(&self) -> Option<(At, At)> {
        let mut found: Option<(At, At)> = None;
        let mut see = |(x, y): At| {
            let ((l, b), (r, t)) = found.unwrap_or(((x, y), (x, y)));
            found = Some(((l.min(x), b.min(y)), (r.max(x), t.max(y))));
        };
        for step in &self.steps {
            match step {
                Step::Move(p) | Step::Line(p) => see(*p),
                Step::Arc { to, via, .. } => {
                    see(*to);
                    see(*via);
                }
            }
        }
        found
    }
}
