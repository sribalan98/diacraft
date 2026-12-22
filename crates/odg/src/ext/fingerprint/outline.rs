//! The parts of an outline, each as the file spells it (borrowed from the element or from what the writer wrote).

use crate::ext::fingerprint::OutlineKind;

/// The parts of an outline, each as the file spells it (borrowed from the element or from what the writer wrote).
#[derive(Clone, Debug)]
pub(crate) struct Outline<'a> {
    pub kind: OutlineKind,
    /// `draw:enhanced-path`, `svg:d` or `draw:points`.
    pub path: Option<&'a str>,
    /// `svg:viewBox`.
    pub view_box: Option<&'a str>,
    /// `draw:type`.
    pub shape_type: Option<&'a str>,
    /// `draw:modifiers`.
    pub modifiers: Option<&'a str>,
    /// Each `draw:equation`: its `draw:name` and `draw:formula`, in order.
    pub equations: Vec<(&'a str, &'a str)>,
    /// Each `draw:handle`: its attributes, in the order the file has them.
    pub handles: Vec<Vec<(&'a str, &'a str)>>,
}

impl<'a> Outline<'a> {
    pub(crate) fn new(kind: OutlineKind) -> Outline<'a> {
        Outline { kind, path: None, view_box: None, shape_type: None, modifiers: None, equations: Vec::new(), handles: Vec::new() }
    }

    /// The bytes the fingerprint reads: for the charge of the work.
    pub(crate) fn bytes(&self) -> usize {
        let one = |o: Option<&str>| o.map_or(0, str::len);
        let eq: usize = self.equations.iter().map(|(n, f)| n.len() + f.len()).sum();
        let handles: usize = self.handles.iter().flatten().map(|(n, v)| n.len() + v.len()).sum();
        one(self.path) + one(self.view_box) + one(self.shape_type) + one(self.modifiers) + eq + handles
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/fingerprint/outline/tests.rs"]
mod tests;
