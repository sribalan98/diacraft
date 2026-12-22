//! What a value can be of.

/// What a value can be of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Domain {
    Root,
    Graph,
    Node,
    Edge,
    Hyperedge,
    Port,
    Endpoint,
    All,
}

impl Domain {
    pub(super) fn of(name: &str) -> Option<Domain> {
        Some(match name {
            "graphml" => Domain::Root,
            "graph" => Domain::Graph,
            "node" => Domain::Node,
            "edge" => Domain::Edge,
            "hyperedge" => Domain::Hyperedge,
            "port" => Domain::Port,
            "endpoint" => Domain::Endpoint,
            "all" => Domain::All,
            _ => return None,
        })
    }
}
