//! A step of Decrease Indent or Increase Indent.

/// A step of Decrease Indent or Increase Indent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Indent {
    Increase,
    Decrease,
}

impl Indent {
    pub fn word(self) -> &'static str {
        match self {
            Indent::Increase => "increase",
            Indent::Decrease => "decrease",
        }
    }

    pub fn from_word(word: &str) -> Option<Indent> {
        [Indent::Increase, Indent::Decrease].into_iter().find(|i| i.word().eq_ignore_ascii_case(word))
    }
}
