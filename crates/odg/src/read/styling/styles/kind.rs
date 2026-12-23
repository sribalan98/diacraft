//! Which properties element of a style a property is on.

/// Which properties element of a style a property is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Kind {
    Graphic,
    Paragraph,
    Text,
}

impl Kind {
    pub(super) fn at(self) -> usize {
        match self {
            Kind::Graphic => 0,
            Kind::Paragraph => 1,
            Kind::Text => 2,
        }
    }
}

impl PartialOrd for Kind {
    fn partial_cmp(&self, other: &Kind) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Kind {
    fn cmp(&self, other: &Kind) -> std::cmp::Ordering {
        self.at().cmp(&other.at())
    }
}
