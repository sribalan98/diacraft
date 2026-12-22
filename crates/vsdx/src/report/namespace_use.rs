//! How many VSDX parts were in each vocabulary (`ns.rs`).

use crate::ns::Ns;

/// How many VSDX parts were in each vocabulary (`ns.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NamespaceUse {
    pub main_2012: usize,
    pub core_2011: usize,
    /// A part with no default namespace, read as the reference app's.
    pub none: usize,
    /// A part whose root is in another namespace (it is not read as the reference app's).
    pub other: usize,
}

impl NamespaceUse {
    pub(crate) fn count(&mut self, ns: Ns) {
        match ns {
            Ns::Main2012 => self.main_2012 += 1,
            Ns::Core2011 => self.core_2011 += 1,
            Ns::None => self.none += 1,
            Ns::Other => self.other += 1,
        }
    }
}
