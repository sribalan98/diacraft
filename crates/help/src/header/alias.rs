//! A topic that was merged into another: the other's header lists it in `aliases`, as `old-id`, or `old-id=folder/name` where its page was not `help/<id>`.

use super::default_path;

/// A topic that was merged into another: the other's header lists it in `aliases`, as `old-id`, or `old-id=folder/name` where its page was not `help/<id>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alias {
    /// The id the merged topic had.
    pub id: String,
    /// Where its page was, when not `help/<id>`.
    pub path: Option<String>,
}

impl Alias {
    /// Where the merged topic's page was.
    pub fn path_or_default(&self) -> String {
        self.path.clone().unwrap_or_else(|| default_path(&self.id))
    }
}
