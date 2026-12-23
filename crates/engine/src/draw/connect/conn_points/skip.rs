//! Why a shape could not be read: its own fault, or the call's.

use super::Spent;

/// Why a shape could not be read: its own fault, or the call's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Skip {
    /// The shape went past a cap of its own (rows, sections, a number too big to add), in words that name it.
    Shape(String),
    /// The call spent one of its limits on this shape or on one before it.
    Call(Spent),
}

impl Skip {
    /// The words the answer tells for the shape `id`.
    pub fn words(&self, id: u32) -> String {
        match self {
            Skip::Shape(words) => words.clone(),
            Skip::Call(spent) => format!("shape {id}: {}", spent.words()),
        }
    }
}
