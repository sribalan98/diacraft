//! The masters a stencil lists, in order ([`Catalogue::listed`](super::Catalogue::listed)).

use crate::stencil::MasterSpec;

/// The masters a stencil lists, in order ([`Catalogue::listed`](super::Catalogue::listed)).
#[derive(Clone)]
pub(in crate::stencil) enum Listed {
    Own(std::slice::Iter<'static, MasterSpec>),
    Members(std::slice::Iter<'static, &'static MasterSpec>),
}

impl Iterator for Listed {
    type Item = &'static MasterSpec;

    fn next(&mut self) -> Option<&'static MasterSpec> {
        match self {
            Listed::Own(masters) => masters.next(),
            Listed::Members(members) => members.next().copied(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            Listed::Own(masters) => masters.size_hint(),
            Listed::Members(members) => members.size_hint(),
        }
    }
}

impl ExactSizeIterator for Listed {}
