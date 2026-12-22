//! A name in a dotted path, with the `[index]` after it if there is one.

use std::sync::Arc;

/// A name in a dotted path, with the `[index]` after it if there is one.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    /// The name as written, in its own case. A name in single quotes is given without them and with `''`
    /// read as `'`.
    pub name: Arc<str>,
    /// The `[...]` after the name: `Char.Size[2]`, `Pages[Site-2]`.
    pub index: Option<Index>,
}

/// What a `[...]` holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Index {
    /// A whole number, `[2]`. For a row it is the row number of R40 (the row's `IX` plus one outside Geometry).
    Number(u32),
    /// Anything else, `[Site-2]`, or text in single quotes (`['2']` is the name `2`).
    Name(Arc<str>),
}

impl Segment {
    /// A name with no index.
    pub fn new(name: &str) -> Segment {
        Segment { name: Arc::from(name), index: None }
    }
}
