//! The elements of a shape the reader makes the title and the description of: the first plain one of each kind.

/// The elements of a shape the reader makes the title and the description of: the first plain one of each kind.
pub(super) struct Found {
    pub(super) title: Option<Place>,
    pub(super) description: Option<Place>,
}

/// Where an element of the title or the description stands in the part: where its unit starts, where it ends, and the bytes between its tags.
type Place = (usize, usize, (usize, usize));

impl Found {
    pub(super) fn of(kids: &[super::super::super::super::markup::scan::Kid]) -> Found {
        use super::super::super::super::markup::scan::Kid;
        let find = |desc: bool| {
            kids.iter().find_map(|k| match k {
                Kid::Alt { desc: d, plain: true, lead, end, content } if *d == desc => Some((*lead, *end, *content)),
                _ => None,
            })
        };
        Found { title: find(false), description: find(true) }
    }

    pub(super) fn of_kind(&self, desc: bool) -> Option<Place> {
        if desc { self.description } else { self.title }
    }
}
