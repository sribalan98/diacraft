//! The words of a supertip: the title, the description of the tips table, and why the control is off (or what else it must be told).

/// The words of a supertip: the title, the description of the tips table, and why the control is off (or what else it must be told).
pub(crate) struct Supertip {
    pub(crate) title: String,
    pub(crate) description: Option<String>,
    pub(crate) notes: Vec<String>,
}

impl Supertip {
    /// The words in one piece, as a screen reader hears them.
    pub(super) fn spoken(&self) -> String {
        let mut out = vec![self.title.as_str()];
        out.extend(self.description.as_deref());
        out.extend(self.notes.iter().map(String::as_str));
        out.join("\n")
    }

    /// Whether there is anything beside the control's name to say: a menu row that has nothing more shows no tip.
    pub(crate) fn says_more_than(&self, name: &str) -> bool {
        self.title != name || self.description.is_some() || !self.notes.is_empty()
    }
}
