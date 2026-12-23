//! A group that the rule asked to refit and that was left as it was, or a connector glued to a refitted group that was not routed again, with the reason, in words.

/// A group that the rule asked to refit and that was left as it was, or a connector glued to a refitted group that was not routed again, with the reason, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Left {
    pub page: u32,
    /// The `ID` of the group, or of the connector.
    pub id: u32,
    /// `"group"` or `"connector"`.
    pub kind: &'static str,
    pub why: String,
}

impl Left {
    pub(super) fn group(page: u32, id: u32, why: String) -> Left {
        Left { page, id, kind: "group", why }
    }

    pub(super) fn connector(page: u32, id: u32, why: String) -> Left {
        Left { page, id, kind: "connector", why: format!("it was not routed again ({why}): its ends follow the frame, its route is the one it had") }
    }

    /// A connector routed without going round other shapes, since the edit's routing work ran out (`crate::draw::sheet::settle::MAX_WORK_PER_EDIT`).
    pub(in crate::draw) fn not_around(page: u32, id: u32) -> Left {
        Left { page, id, kind: "connector", why: "it was routed without going round other shapes: the edit's routing work ran out".to_owned() }
    }

    /// A connector a plain edit (a move, a resize, a new connector) did not route again, past the tries of the edit ([`crate::draw::MAX_ROUTED_PER_EDIT`]).
    pub(in crate::draw) fn not_routed(page: u32, id: u32) -> Left {
        Left {
            page,
            id,
            kind: "connector",
            why: format!(
                "it was not routed again (an edit routes {} connectors again at the most): its ends follow the shapes they are glued to, its route is the one it had",
                crate::draw::MAX_ROUTED_PER_EDIT
            ),
        }
    }
}
