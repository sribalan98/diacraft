//! A geometry section written back: its body, its fill, line and show flags, and whether it stands as the reader gave it.

use super::Run;
use crate::write::elements::geometry::Body;
use crate::write::elements::geometry::Class;

#[derive(Debug)]
pub(super) struct Sec {
    pub(super) body: Body,
    pub(super) no_fill: bool,
    pub(super) no_line: bool,
    pub(super) no_show: bool,
    /// The reader gives this section back from the path as it is: numbered as it stands, its flags and rows in the forms the reader writes, one run.
    pub(super) reproduced: bool,
}

impl Sec {
    pub(super) fn class(&self) -> Class {
        match (self.no_show || (self.no_fill && self.no_line), self.no_fill, self.no_line) {
            (true, ..) => Class::Hidden,
            (false, false, false) => Class::Both,
            (false, false, true) => Class::FillOnly,
            (false, true, _) => Class::StrokeOnly,
        }
    }

    pub(super) fn runs(&self) -> &[Run] {
        match &self.body {
            Body::Runs(runs) => runs,
            Body::Ellipse(_) => &[],
        }
    }

    pub(super) fn fills(&self) -> bool {
        matches!(self.class(), Class::Both | Class::FillOnly)
    }

    pub(super) fn strokes(&self) -> bool {
        matches!(self.class(), Class::Both | Class::StrokeOnly)
    }

    /// The single or closed: a section whose runs one ring through them fills as its subpaths do.
    pub(super) fn fills_as_subpaths(&self) -> bool {
        self.runs().len() <= 1 || self.runs().iter().all(Run::closed)
    }
}
