//! What a rule that follows an edit said and made (`draw::garden::follow`, `draw::panel::follow`): the words for the answer of the command that made the edit, `(page, id)` of the highest `ID` it gave on each page it made shapes on, which the session keeps from being given again, and whether it put the drawing back.

/// What a rule that follows an edit said and made (`draw::garden::follow`, `draw::panel::follow`): the words for the answer of the command that made the edit,
/// `(page, id)` of the highest `ID` it gave on each page it made shapes on, which the session keeps from being given again, and whether it put the drawing back. A rule names the
/// fields it has to say and takes the others from `..Followed::default()`.
#[derive(Debug, Default)]
pub(crate) struct Followed {
    pub notes: Vec<String>,
    pub ids: Vec<(u32, u32)>,
    /// The rule put the drawing back as it was before the edit (a breaker nudged inside its own space goes back to its middle), so the undo step may go, with no words to say it.
    /// The step goes only if the drawing is what it was: an edit that changed something else keeps its step. A rule that wrote words does not need to set it.
    pub put_back: bool,
}

impl Followed {
    /// This, then what `other` said and made.
    pub(crate) fn and(mut self, other: Followed) -> Followed {
        self.notes.extend(other.notes);
        self.ids.extend(other.ids);
        self.put_back |= other.put_back;
        self
    }
}
