//! Where a cell is found: its own, its master's or a style's, or nowhere.

/// Where a cell is found: its own, its master's or a style's, or nowhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Local,
    Inherited,
    Default,
}

impl Origin {
    pub fn word(self) -> &'static str {
        match self {
            Origin::Local => "local",
            Origin::Inherited => "inherited",
            Origin::Default => "default",
        }
    }
}
