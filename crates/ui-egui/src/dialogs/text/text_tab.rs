//! The tabs of the dialog.

/// The tabs of the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextTab {
    Font,
    Character,
    Paragraph,
    TextBlock,
    Tabs,
    Bullets,
}

impl TextTab {
    pub const ALL: [TextTab; 6] = [TextTab::Font, TextTab::Character, TextTab::Paragraph, TextTab::TextBlock, TextTab::Tabs, TextTab::Bullets];

    pub const fn name(self) -> &'static str {
        match self {
            TextTab::Font => "Font",
            TextTab::Character => "Character",
            TextTab::Paragraph => "Paragraph",
            TextTab::TextBlock => "Text Block",
            TextTab::Tabs => "Tabs",
            TextTab::Bullets => "Bullets",
        }
    }

    pub fn from_name(name: &str) -> Option<TextTab> {
        TextTab::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(name.trim()))
    }
}
