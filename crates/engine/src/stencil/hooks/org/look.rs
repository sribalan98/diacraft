//! The eleven families of org chart shapes (and the other specs' R3): DiaCraft's own names and looks.

/// The eleven families of org chart shapes (and the other specs' R3): DiaCraft's own names and looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Look {
    Outline,
    Shaded,
    Round,
    Tab,
    Stack,
    Raised,
    Spacious,
    SideBar,
    Underline,
    Split,
    Compact,
}

impl Look {
    /// Every family, in the stencils' order in More Shapes (option (b)): More Shapes keeps this order; the Change Style gallery is
    /// [`Look::GALLERY`].
    pub(crate) const ALL: [Look; 11] = [
        Look::Outline,
        Look::Shaded,
        Look::Compact,
        Look::Round,
        Look::Tab,
        Look::Stack,
        Look::Raised,
        Look::Spacious,
        Look::SideBar,
        Look::Split,
        Look::Underline,
    ];

    /// The ten families of the Change Style (Families) gallery, in the reference's order: no Cards. Compact is DiaCraft's name for the
    /// reference's Cards, so it is no tile. That is DiaCraft's own rule: `orgchart.change_family` still takes `compact`, so a drawing that already uses it keeps working.
    pub(crate) const GALLERY: [Look; 10] =
        [Look::Outline, Look::Tab, Look::SideBar, Look::Split, Look::Shaded, Look::Round, Look::Stack, Look::Spacious, Look::Underline, Look::Raised];

    /// The id `orgchart.change_family` takes: the stencil's id without its `orgchart-` prefix.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Look::Outline => "outline",
            Look::Shaded => "shaded",
            Look::Round => "round",
            Look::Tab => "tab",
            Look::Stack => "stack",
            Look::Raised => "raised",
            Look::Spacious => "spacious",
            Look::SideBar => "side-bar",
            Look::Underline => "underline",
            Look::Split => "split",
            Look::Compact => "compact",
        }
    }

    /// The family's name, as the gallery shows it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Look::Outline => "Outline",
            Look::Shaded => "Shaded",
            Look::Round => "Round",
            Look::Tab => "Tab",
            Look::Stack => "Stack",
            Look::Raised => "Raised",
            Look::Spacious => "Spacious",
            Look::SideBar => "Side Bar",
            Look::Underline => "Underline",
            Look::Split => "Split",
            Look::Compact => "Compact",
        }
    }

    /// The id of the family's stencil.
    pub(crate) fn stencil(self) -> &'static str {
        match self {
            Look::Outline => "orgchart",
            Look::Shaded => "orgchart-shaded",
            Look::Round => "orgchart-round",
            Look::Tab => "orgchart-tab",
            Look::Stack => "orgchart-stack",
            Look::Raised => "orgchart-raised",
            Look::Spacious => "orgchart-spacious",
            Look::SideBar => "orgchart-side-bar",
            Look::Underline => "orgchart-underline",
            Look::Split => "orgchart-split",
            Look::Compact => "orgchart-compact",
        }
    }

    /// The family of the word `word` ([`Look::word`]), or of its stencil's id.
    pub(crate) fn parse(word: &str) -> Option<Look> {
        Look::ALL.into_iter().find(|l| l.word() == word || l.stencil() == word)
    }
}
