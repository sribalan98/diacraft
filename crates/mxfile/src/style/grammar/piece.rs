//! One piece of a style string: its text and where it starts in the string, so that a value can be named by its place (a `Span` of the string) and never copied.

/// One piece of a style string: its text and where it starts in the string, so that a value can be named by its place (a `Span` of the string) and never copied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece<'a> {
    /// What lies between two `;`, as written.
    pub text: &'a str,
    /// The byte of the style string the piece starts at.
    pub offset: usize,
}

impl<'a> Piece<'a> {
    /// The key and the value of a piece that holds `=`: the key is what comes before the first one, the value all that comes after it. `None` for a piece with no `=`, which names a
    /// style.
    pub fn pair(&self) -> Option<(&'a str, &'a str)> {
        self.text.split_once('=')
    }
}
