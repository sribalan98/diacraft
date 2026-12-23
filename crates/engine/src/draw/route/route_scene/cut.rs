//! What a scene could not read in full: nothing shows it to a person yet.

/// What a scene could not read in full: nothing shows it to a person yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cut {
    /// A two-dimensional top-level shape or a group member past [`Caps::shapes`](crate::draw::route::route_scene::Caps::shapes) was not read.
    pub shapes: bool,
    /// A one-dimensional top-level shape past [`Caps::lines`](crate::draw::route::route_scene::Caps::lines) was not read: a connector among them has no wire.
    pub lines: bool,
    /// A connector past [`Caps::route_rows`](crate::draw::route::route_scene::Caps::route_rows) rows of routes has no wire.
    pub route_rows: bool,
    /// A connector of more than [`Caps::rows_each`](crate::draw::route::route_scene::Caps::rows_each) rows has no wire.
    pub long_routes: bool,
    /// `Connect` rows past [`Caps::connect_rows`](crate::draw::route::route_scene::Caps::connect_rows) were not read.
    pub connects: bool,
}

impl Cut {
    /// Whether anything was left unread.
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the scene's tests"))]
    pub(crate) fn any(&self) -> bool {
        self.shapes || self.lines || self.route_rows || self.long_routes || self.connects
    }

    /// What was left unread, in words for the command's answer.
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the scene's tests"))]
    pub(crate) fn words(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.shapes {
            parts.push("the shapes past the first 10,000 of the page");
        }
        if self.lines {
            parts.push("the connectors past the first 100,000 of the page");
        }
        if self.route_rows || self.long_routes {
            parts.push("the routes of the connectors past the rows read for routing");
        }
        if self.connects {
            parts.push("the glue past the first 400,000 rows");
        }
        if parts.is_empty() {
            return String::new();
        }
        format!("the page was read in part for routing: {} were not read, so a route may go through what they hold", parts.join(" and "))
    }
}
