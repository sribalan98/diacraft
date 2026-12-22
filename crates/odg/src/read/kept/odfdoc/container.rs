//! Which container of styles an element is in.

use crate::read::styling::styles::File;

/// Which container of styles an element is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Container {
    /// `office:styles`.
    Common,
    /// `office:automatic-styles` of either part.
    Auto,
    /// `office:master-styles`: a master page that holds no shape, kept whole.
    Master,
    /// The automatic styles of `content.xml` of the graphic, paragraph and text families that **nothing names**, kept whole: a style with no name, one that no shape, paragraph
    /// or run found, and the second of a name a container holds twice.
    Unused,
    /// The same of `styles.xml`.
    UnusedStyles,
}

impl Container {
    /// The container an element read from `_file` is in: a common style (`office:styles`) or an automatic one.
    pub(crate) fn of(_file: File, common: bool) -> Container {
        if common { Container::Common } else { Container::Auto }
    }

    pub(super) fn word(self) -> &'static str {
        match self {
            Container::Common => "common",
            Container::Auto => "auto",
            Container::Master => "master",
            Container::Unused => "unused",
            Container::UnusedStyles => "unused-styles",
        }
    }
}
