//! What the page puts on a path of a shape, for a picture that draws lines and no fills (a master's tile).

/// What the page puts on a path of a shape, for a picture that draws lines and no fills (a master's tile).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink {
    /// It draws a line along the path.
    pub line: bool,
    /// It fills the path with something that shows on white paper (`fill_shows`).
    pub colour: bool,
}

impl Ink {
    /// A path the page draws a line along, with no fill that matters.
    pub const LINE: Ink = Ink { line: true, colour: false };
}
