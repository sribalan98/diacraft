//! The homes of a position's two words: the name's and the title's.

use super::Home;
use super::Role;
use diacraft_doc::ShapeRef;

/// The homes of a position's two words: the name's and the title's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextHomes {
    pub name: Home,
    pub title: Home,
}

impl TextHomes {
    /// The shapes that hold the words, each once, the name's first.
    pub fn sheets(&self) -> Vec<ShapeRef> {
        let mut out = vec![self.name.at.clone()];
        if self.title.at != self.name.at {
            out.push(self.title.at.clone());
        }
        out
    }

    /// Whether the position `at` holds a word itself (the single form, the ten families' title).
    pub fn on(&self, at: &ShapeRef) -> bool {
        self.name.at == *at || self.title.at == *at
    }

    /// The homes that are not the position `at`: members, at any depth, with the role of the word each holds.
    pub fn members(&self, at: &ShapeRef) -> Vec<(Role, &Home)> {
        let mut out: Vec<(Role, &Home)> = Vec::new();
        if self.name.at != *at {
            out.push((Role::Name, &self.name));
        }
        if self.title.at != *at && self.title.at != self.name.at {
            out.push((Role::Title, &self.title));
        }
        out
    }
}
