//! Why a print cannot be planned.

use std::fmt;

use crate::PageId;

use super::MAX_SHEETS_PER_PAGE;

/// Why a print cannot be planned. The words hold no path and no command id.
#[derive(Clone, Debug, PartialEq)]
pub enum PrintError {
    /// The document has no page with this `ID`.
    NoSuchPage(PageId),
    /// The page has no size, so there is nothing to put on paper.
    NoPageSize { name: String },
    /// The margins leave no room on the sheet.
    NoPrintableArea { name: String, width: f64, height: f64 },
    /// The page would take more sheets than a print may.
    TooManySheets { name: String, needed: u64 },
    /// The print has more sheets or pages than a print may.
    TooLarge(String),
    /// Nothing is left to print: the drawing has no page that prints.
    NothingToPrint,
    /// **Custom Print**: the pages `from` to `to` (counted from 1) are not pages of the `count` a print of the whole drawing covers.
    PagesOutOfRange { from: u32, to: u32, count: usize },
    /// **Current View**: the part in view shows none of the page.
    NothingInView { name: String },
    /// **Print Selection** with no shape selected.
    NothingSelected,
    /// **Print Selection**: the page has no shape with this `ID`.
    NoShape { page: String, id: u32 },
}

impl fmt::Display for PrintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrintError::NoSuchPage(id) => write!(f, "the drawing has no page {id}"),
            PrintError::NoPageSize { name } => write!(f, "the page {name} has no size, so there is nothing to print"),
            PrintError::NoPrintableArea { name, width, height } => {
                write!(f, "the margins of the page {name} leave {width:.2} by {height:.2} inches of the sheet to print on; make the margins smaller")
            }
            PrintError::TooManySheets { name, needed } => write!(
                f,
                "the page {name} would take {needed} sheets of paper, and the most DiaCraft prints for one page is {MAX_SHEETS_PER_PAGE}; \
                 print it smaller or on larger paper"
            ),
            PrintError::TooLarge(what) => write!(f, "this print is too large: {what}"),
            PrintError::NothingToPrint => write!(f, "the drawing has no page to print"),
            PrintError::PagesOutOfRange { from, to, count } => {
                if *from == 0 || *to == 0 {
                    write!(f, "pages are counted from 1, so a print of pages {from} to {to} cannot be made")
                } else if from > to {
                    write!(f, "the first page to print, {from}, comes after the last, {to}")
                } else if *count == 1 {
                    let past = if *from > 1 { from } else { to };
                    write!(f, "the drawing has 1 page to print, and page {past} is past it")
                } else {
                    let past = if usize::try_from(*from).is_ok_and(|n| n > *count) { from } else { to };
                    write!(f, "the drawing has {count} pages to print, and page {past} is past them")
                }
            }
            PrintError::NothingInView { name } => {
                write!(f, "the part of the drawing in view shows none of the page {name}, so there is nothing to print")
            }
            PrintError::NothingSelected => write!(f, "nothing is selected: select the shapes to print first"),
            PrintError::NoShape { page, id } => write!(f, "the page {page} has no shape {id}"),
        }
    }
}

impl std::error::Error for PrintError {}
