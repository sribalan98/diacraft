//! The names of the functions an expression calls, each once.

use std::cell::Cell;
use std::collections::HashSet;
use std::sync::Arc;

use super::met_name::MetName;

/// The names met: in the order met, each once without regard to letter case, with a set of them beside the list so that a name is looked up and not searched for.
pub(super) struct MetNames<'c> {
    out: Vec<Arc<str>>,
    met: HashSet<MetName<'c>>,
    compared: &'c Cell<usize>,
}

impl<'c> MetNames<'c> {
    /// No name met yet. Each comparison of two names is counted in `compared`.
    pub(super) fn new(compared: &'c Cell<usize>) -> MetNames<'c> {
        MetNames { out: Vec::new(), met: HashSet::new(), compared }
    }

    /// Adds `name`, unless it was met in any letter case.
    pub(super) fn add(&mut self, name: &Arc<str>) {
        if self.met.insert(MetName { lower: name.to_ascii_lowercase(), compared: self.compared }) {
            self.out.push(Arc::clone(name));
        }
    }

    /// The names, in the order met.
    pub(super) fn into_names(self) -> Vec<Arc<str>> {
        self.out
    }
}
