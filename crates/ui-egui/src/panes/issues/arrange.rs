//! How the rows are arranged: the engine's order (the rules in order and each rule's issues in order), or by one column.

/// How the rows are arranged: the engine's order (the rules in order and each rule's issues in order), or by one column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Arrange {
    #[default]
    Rules,
    Rule,
    Category,
    Page,
}

impl Arrange {
    /// The words of the menu's row.
    pub(super) fn words(self) -> &'static str {
        match self {
            Arrange::Rules => "Arrange by Order of Rules",
            Arrange::Rule => "Arrange by Rule",
            Arrange::Category => "Arrange by Category",
            Arrange::Page => "Arrange by Page",
        }
    }

    /// The word the window state says.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Arrange::Rules => "rules",
            Arrange::Rule => "rule",
            Arrange::Category => "category",
            Arrange::Page => "page",
        }
    }
}
