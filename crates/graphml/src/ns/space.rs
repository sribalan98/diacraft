//! Which vocabulary an element belongs to.

/// GraphML's own, and the one its document type names.
const GRAPHML: [&str; 2] = ["http://graphml.graphdrawing.org/xmlns", "http://graphml.graphdrawing.org/xmlns/graphml"];

/// The namespace of the elements that hold a drawing's look.
const LOOKS: &str = "http://www.yworks.com/xml/graphml";

/// Which vocabulary an element belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    Graphml,
    Looks,
    /// Another program's, or a prefix nothing binds.
    Foreign,
}

impl Space {
    pub(super) fn of(uri: Option<&str>) -> Space {
        match uri.filter(|uri| !uri.is_empty()) {
            None => Space::Graphml,
            Some(uri) if GRAPHML.contains(&uri) => Space::Graphml,
            Some(LOOKS) => Space::Looks,
            Some(_) => Space::Foreign,
        }
    }
}
