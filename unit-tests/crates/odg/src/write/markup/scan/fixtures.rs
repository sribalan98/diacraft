//! Fixtures for the scan's tests: a scope with the prefixes and least prefixes a test gives it.

use super::Scopes;
use super::scopes::Snapshot;
use crate::read::values::names::Ns;

impl Scopes {
    /// A scope for a tag that uses these prefixes (each with the namespace it stands for) and sees these least prefixes bound to ODF's drawing
    /// and svg namespaces; and its number.
    pub(crate) fn with_scope(prefixes: &[(&str, Ns)], draw: Option<&str>, svg: Option<&str>) -> (Scopes, u32) {
        let mut scopes = Scopes::default();
        let snapshot = Snapshot {
            prefixes: prefixes.iter().map(|(prefix, ns)| ((*prefix).to_owned(), (*ns, false))).collect(),
            odf: [draw.map(str::to_owned), svg.map(str::to_owned), None, None, None, None, None],
        };
        scopes.snapshots.push(snapshot);
        (scopes, 0)
    }
}
