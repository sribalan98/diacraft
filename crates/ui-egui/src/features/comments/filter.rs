//! What the pane's Filter by list lists.

use super::{Author, Row};

/// What the pane's Filter by list lists. The window's own: no command, no undo step, not saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Filter {
    /// Every thread of the drawing.
    #[default]
    All,
    /// The threads of the page on view.
    Page,
    /// Every thread; choosing it brings the page of the newest comment into view.
    Recent,
    /// The threads that are collapsed. None counts as collapsed: Collapse Comment only takes the chosen card back to its box.
    Collapsed,
    /// The threads that are not collapsed, which is every one.
    Expanded,
    /// The comments and replies one author wrote.
    By(Author),
}

impl Filter {
    /// The entries every drawing's list has, top to bottom; one for each author follows them.
    pub(super) const FIXED: [Filter; 5] = [Filter::All, Filter::Page, Filter::Recent, Filter::Collapsed, Filter::Expanded];

    /// The words of its row, which the box shows when it is chosen.
    pub(super) fn words(&self) -> String {
        match self {
            Filter::All => "All".to_owned(),
            Filter::Page => "Page".to_owned(),
            Filter::Recent => "Recent".to_owned(),
            Filter::Collapsed => "Collapsed".to_owned(),
            Filter::Expanded => "Expanded".to_owned(),
            Filter::By(author) => author.words(),
        }
    }

    /// The end of the element's name of one of the [`Filter::FIXED`] entries, `comments.filter.<key>`. An author's is `author.<n>`.
    pub(super) fn key(&self) -> &'static str {
        match self {
            Filter::All => "all",
            Filter::Page => "page",
            Filter::Recent => "recent",
            Filter::Collapsed => "collapsed",
            Filter::Expanded => "expanded",
            Filter::By(_) => "author",
        }
    }

    /// Whether the thread of `root` is listed while the page `on_view` shows. `replies` are the replies to `root`.
    pub(super) fn lists<'a>(&self, root: &Row, replies: impl IntoIterator<Item = &'a Row>, on_view: Option<u32>) -> bool {
        match self {
            Filter::All | Filter::Recent | Filter::Expanded => true,
            Filter::Page => Some(root.page) == on_view,
            Filter::Collapsed => false,
            Filter::By(author) => author.wrote(root) || replies.into_iter().any(|r| author.wrote(r)),
        }
    }

    /// Whether a comment or reply of a listed thread shows: an author's entry shows only what that author wrote.
    pub(super) fn shows(&self, row: &Row) -> bool {
        match self {
            Filter::By(author) => author.wrote(row),
            Filter::All | Filter::Page | Filter::Recent | Filter::Collapsed | Filter::Expanded => true,
        }
    }

    /// What the pane says when the drawing has comments and the entry lists none of them.
    pub(super) fn none_listed(&self) -> &'static str {
        match self {
            Filter::Collapsed => "No comments are collapsed.",
            Filter::All | Filter::Page | Filter::Recent | Filter::Expanded | Filter::By(_) => "No comments on this page.",
        }
    }
}
