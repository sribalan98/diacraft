//! A colour of the palette.

/// A colour of the palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Ink {
    Teal,
    Rust,
    Gold,
    Leaf,
    Sky,
    Plum,
    Paper,
    Slate,
    Line,
    /// The green of the Enter point: a literal colour, which no theme changes.
    Go,
    /// The red of the Exit point: a literal colour.
    Stop,
}

impl Ink {
    /// The formula of the ink: a theme colour with our default, or the literal colour.
    pub(in crate::stencil) const fn formula(self) -> &'static str {
        match self {
            Ink::Teal => "THEMEVAL(\"AccentColor\",RGB(36,117,134))",
            Ink::Rust => "THEMEVAL(\"AccentColor2\",RGB(184,98,66))",
            Ink::Gold => "THEMEVAL(\"AccentColor3\",RGB(219,166,62))",
            Ink::Leaf => "THEMEVAL(\"AccentColor4\",RGB(90,138,80))",
            Ink::Sky => "THEMEVAL(\"AccentColor5\",RGB(148,190,214))",
            Ink::Plum => "THEMEVAL(\"AccentColor6\",RGB(122,92,140))",
            Ink::Paper => "THEMEVAL(\"Light\",RGB(252,251,248))",
            Ink::Slate => "THEMEVAL(\"AccentColor\",RGB(86,104,120))",
            Ink::Line => "THEMEVAL(\"Dark\",RGB(34,44,54))",
            Ink::Go => "RGB(74,150,86)",
            Ink::Stop => "RGB(196,72,58)",
        }
    }
}
