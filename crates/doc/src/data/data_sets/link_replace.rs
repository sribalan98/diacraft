//! What linking a row to a shape that is linked to another row of the set already does.

/// What linking a row to a shape that is linked to another row of the set already does. The numbers are Never 0, Always 1, Prompt 2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkReplace {
    Never,
    Always,
    #[default]
    Prompt,
}

impl LinkReplace {
    pub const ALL: [LinkReplace; 3] = [LinkReplace::Never, LinkReplace::Always, LinkReplace::Prompt];

    pub const fn code(self) -> u8 {
        match self {
            LinkReplace::Never => 0,
            LinkReplace::Always => 1,
            LinkReplace::Prompt => 2,
        }
    }

    pub fn from_code(code: u32) -> Option<LinkReplace> {
        LinkReplace::ALL.into_iter().find(|r| u32::from(r.code()) == code)
    }

    /// The word the commands use.
    pub const fn word(self) -> &'static str {
        match self {
            LinkReplace::Never => "never",
            LinkReplace::Always => "always",
            LinkReplace::Prompt => "prompt",
        }
    }

    pub fn from_word(text: &str) -> Option<LinkReplace> {
        let word = text.trim().to_ascii_lowercase();
        LinkReplace::ALL.into_iter().find(|r| r.word() == word)
    }
}
