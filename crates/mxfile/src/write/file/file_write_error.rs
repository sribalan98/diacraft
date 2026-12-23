//! Why a file was refused (W-R12): each says what passed which cap, in words, by `Display`.

use crate::error::size_words;

/// Why a file was refused (W-R12): each says what passed which cap, in words, by `Display`. A page is named by its name, cut and escaped; a value of the file's
/// own attributes has no page, and an empty name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileWriteError {
    TooManyPages {
        pages: usize,
        cap: usize,
    },
    TooManyCells {
        page: String,
        cells: usize,
        cap: usize,
    },
    AttributeTooLarge {
        page: String,
        cap: usize,
    },
    PageTooLarge {
        page: String,
        cap: usize,
    },
    FileTooLarge {
        cap: usize,
    },
    /// A page holds more elements, or more XML items, than the reader takes.
    TooManyElements {
        page: String,
        cap: usize,
    },
    /// The reader refuses the file that was written, with its class and in its words: its budgets of work and of memory above all.
    ReadBackRefused {
        class: &'static str,
        reason: String,
    },
    /// The file is larger than the `content` of an SVG picture holds (W-R14).
    ContentTooLarge {
        cap: usize,
    },
    /// The picture of the page is not one that can hold the file.
    PictureUnreadable,
}

impl std::fmt::Display for FileWriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let size = |cap: usize| size_words(u64::try_from(cap).unwrap_or(u64::MAX));
        match self {
            FileWriteError::TooManyPages { pages, cap } => {
                write!(f, "a diagram holds at most {cap} pages, and this drawing has {pages}")
            }
            FileWriteError::TooManyCells { page, cells, cap } => write!(
                f,
                "the page \"{page}\" holds {cells} cells (its shapes, its connectors, its layers and its root), more than the {cap} a page of a diagram holds"
            ),
            FileWriteError::AttributeTooLarge { page, cap } if page.is_empty() => {
                write!(f, "a value of the drawing's own data is larger than the {} a diagram holds", size(*cap))
            }
            FileWriteError::AttributeTooLarge { page, cap } => {
                write!(f, "a value on the page \"{page}\" is larger than the {} a diagram holds", size(*cap))
            }
            FileWriteError::PageTooLarge { page, cap } => {
                write!(f, "the page \"{page}\" would be larger than the {} a page of a diagram holds", size(*cap))
            }
            FileWriteError::FileTooLarge { cap } => write!(f, "the diagram would be larger than the {} its file holds", size(*cap)),
            FileWriteError::TooManyElements { page, cap } => {
                write!(f, "the page \"{page}\" would hold more than {cap} parts, more than a page of a diagram is read with")
            }
            FileWriteError::ReadBackRefused { reason, .. } => write!(f, "the diagram would be refused when it is opened: {reason}"),
            FileWriteError::ContentTooLarge { cap } => write!(f, "the diagram would be larger than the {} an SVG picture of it holds", size(*cap)),
            FileWriteError::PictureUnreadable => write!(f, "the picture of the page could not hold the diagram"),
        }
    }
}

impl std::error::Error for FileWriteError {}
