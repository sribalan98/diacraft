//! A page of the Data Selector: source, file, table, choice of rows, or key.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    Source,
    File,
    Table,
    Choose,
    Key,
}

impl Page {
    pub(super) fn word(self) -> &'static str {
        match self {
            Page::Source => "source",
            Page::File => "file",
            Page::Table => "table",
            Page::Choose => "choose",
            Page::Key => "key",
        }
    }

    pub(super) fn back(self) -> Option<Page> {
        match self {
            Page::Source => None,
            Page::File => Some(Page::Source),
            Page::Table => Some(Page::File),
            Page::Choose => Some(Page::Table),
            Page::Key => Some(Page::Choose),
        }
    }
}
