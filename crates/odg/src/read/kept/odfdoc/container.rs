//! Which container of styles an element is in.

use crate::read::styling::styles::File;

/// Which container of styles an element is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Container {
    /// `office:styles`.
    Common,
    /// `office:automatic-styles` of `content.xml`; and the page layouts, which only `styles.xml` has.
    Auto,
    /// `office:automatic-styles` of `styles.xml`: what the master pages name.
    AutoStyles,
    /// `office:master-styles`: a master page that holds no shape, kept whole.
    Master,
    /// The automatic styles of `content.xml` of the graphic, paragraph and text families that **no shape, paragraph or run writes**, kept whole: a style with no name, one that none of them
    /// found, and one that markup kept as it was names.
    Unused,
    /// The same of `styles.xml`.
    UnusedStyles,
    /// The automatic styles of `content.xml` of those families that **repeat a name** the part gave another style of the family before them, kept whole under that name: the first style of a
    /// name is the one a reference finds, so a repeat stands after every other style of its part.
    Repeat,
    /// The same of `styles.xml`.
    RepeatStyles,
}

impl Container {
    /// The container an element read from `file` is in: a common style (`office:styles`) or an automatic one, of its part.
    pub(crate) fn of(file: File, common: bool) -> Container {
        match (common, file) {
            (true, _) => Container::Common,
            (false, File::Styles) => Container::AutoStyles,
            (false, File::Content) => Container::Auto,
        }
    }

    pub(super) fn word(self) -> &'static str {
        match self {
            Container::Common => "common",
            Container::Auto => "auto",
            Container::AutoStyles => "auto-styles",
            Container::Master => "master",
            Container::Unused => "unused",
            Container::UnusedStyles => "unused-styles",
            Container::Repeat => "repeat",
            Container::RepeatStyles => "repeat-styles",
        }
    }
}
