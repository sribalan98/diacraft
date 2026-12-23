//! Which of the zero-width things at the two ends of an element round characters stand inside it.

use diacraft_doc::{RawElement, count_read_here};

/// How many of the elements of no character and of the marks, `[elements, marks]`, stand inside an element at its first and at its last place: what the held element of a run says in its children.
#[derive(Clone, Copy, Default)]
pub(super) struct Inside {
    /// At its first place: the last this many stand after its start tag.
    pub(super) first: [usize; 2],
    /// At its last place: the first this many stand before its end tag.
    pub(super) last: [usize; 2],
}

impl Inside {
    /// What `shell` says of its two ends: `None` for an element whose children, if it holds any, are its own.
    pub(super) fn of(shell: &RawElement) -> Option<Inside> {
        let [a, b, c, d] = shell.children.as_slice() else { return None };
        Some(Inside { first: [count_read_here(a)?, count_read_here(b)?], last: [count_read_here(c)?, count_read_here(d)?] })
    }
}
