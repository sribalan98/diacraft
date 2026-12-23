//! What a menu action did to the list, in words for the person.

/// What a menu action did to the list, in words for the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// It was done: "plan.vsdx was added to Favorites."
    Done(String),
    /// It was refused, and nothing changed: "plan.vsdx was not added to Favorites: the list keeps no more than 100 favourites: remove one first."
    Refused(String),
}

impl Said {
    /// The words.
    pub fn words(&self) -> &str {
        match self {
            Said::Done(words) | Said::Refused(words) => words,
        }
    }
}
