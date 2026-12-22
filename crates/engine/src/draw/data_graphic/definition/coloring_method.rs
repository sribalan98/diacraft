//! How Color by Value picks a colour: one colour for each value, or one for each range of values.

/// How Color by Value picks a colour: one colour for each value, or one for each range of values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColoringMethod {
    #[default]
    Unique,
    Range,
}

impl ColoringMethod {
    pub fn word(self) -> &'static str {
        match self {
            ColoringMethod::Unique => "unique",
            ColoringMethod::Range => "range",
        }
    }

    pub fn parse(word: &str) -> Option<ColoringMethod> {
        [ColoringMethod::Unique, ColoringMethod::Range].into_iter().find(|m| m.word() == word)
    }
}
