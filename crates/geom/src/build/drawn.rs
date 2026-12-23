//! What a row does from the pen: its steps, and a warning for each fallback it made.

use kurbo::Point;

use crate::error::WarningKind;
use crate::seg::{Seg, Step};

/// What a row does from the pen: its steps, and a warning for each fallback it made.
#[derive(Default)]
pub(super) struct Drawn {
    pub(super) steps: Vec<Step>,
    pub(super) warnings: Vec<WarningKind>,
}

impl Drawn {
    pub(super) fn line(end: Point) -> Drawn {
        Drawn::seg(Seg::Line(end))
    }

    pub(super) fn seg(seg: Seg) -> Drawn {
        Drawn { steps: vec![Step::Seg(seg)], warnings: Vec::new() }
    }

    pub(super) fn segs(segs: Vec<Seg>) -> Drawn {
        Drawn { steps: segs.into_iter().map(Step::Seg).collect(), warnings: Vec::new() }
    }

    pub(super) fn warned(mut self, kind: WarningKind) -> Drawn {
        self.warnings.push(kind);
        self
    }
}
