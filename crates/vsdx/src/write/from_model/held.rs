//! The model writer: a drawing written from the model alone, with no file to splice into.
//!
//! `write_with(doc, None, ..)` writes a drawing that was never saved by the skeleton (`skeleton.rs`) and the splice machinery, which knows nothing of
//! what a drawing that came from a package holds beside its cells. So a model that holds anything of VSDX is written here instead ([`wanted`]): a
//! document read from a package (`Document::vsdx`), one that holds a part of its own (`Document::parts`), or one with unknown elements of its
//! document. A drawing made new in DiaCraft holds none of it. Both paths give one package of one kind: the same reader reads it, and the same content
//! check compares it. [`write()`] says what is written, and [`Book`] plans and emits it.

mod book;
mod content;
mod master_item;
mod page_item;
mod row_set;
mod type_book;

pub(in crate::write) use book::{Book, CT_COMMENTS, CT_VALIDATION, CT_WINDOWS, Entry, MediaPlan, plausible, wanted, written_new};
pub(in crate::write) use content::Content;
use master_item::MasterItem;
use page_item::PageItem;
pub(in crate::write) use row_set::RowSet;
pub(in crate::write) use type_book::TypeBook;

use std::sync::Arc;

use diacraft_doc::{Document, Part, Theme};

use crate::write::{R, WriteOptions, Written};

pub(in crate::write) const CT_SOLUTIONS: &str = "application/vnd.ms-visio.solutions+xml"; // brand-ok: a content type the format defines
pub(in crate::write) const CT_SOLUTION: &str = "application/vnd.ms-visio.solution+xml"; // brand-ok: a content type the format defines
pub(in crate::write) const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

// ------------------------------------------------------------------------------------------------------------------------ the rows

// ----------------------------------------------------------------------------------------------------------------- what is written

/// What a part is made from.
#[derive(Clone, Copy)]
pub(in crate::write) enum Body<'a> {
    Document,
    Pages,
    Masters,
    Windows,
    Comments,
    Validation,
    Core,
    App,
    Custom,
    SolutionsIndex,
    Solution,
    /// The solution part of the shape data sets (`shape_data_sets.rs`).
    ShapeDataSets,
    Theme(&'a Arc<Theme>),
    Page(usize),
    Master(usize),
    Media(usize),
    Held(&'a Arc<Part>),
    /// A byte string that the data of the other format rides with, in a part of DiaCraft's own (`carry.rs`): the number of the blob in [`Book::carried`].
    Blob(usize),
    /// An object an `.odg` frame carried back, written as an embedding (`objects.rs`): its number in [`Book::embedded`].
    Object(usize),
    /// A data part (`data_sets.rs`), made as it was planned: its number in [`Book::data_bodies`].
    Data(usize),
}

// ----------------------------------------------------------------------------------------------------------------- the items

/// What the writer needs of a page or a master to place it.
pub(in crate::write) trait Item<'a> {
    fn id(&self) -> u32;
    fn rel_id(&self) -> Option<&'a str>;
    fn part_name(&self) -> Option<&'a str>;
    fn content(&self) -> Content<'a>;
    fn ct(&self) -> &'static str;
    fn body(&self) -> Body<'a>;
    /// Whether the item has a part of its own in the file written: it had one, or has content, or is a page of a drawing (a stencil's pages have none).
    fn needs_part(&self, drawing: bool) -> bool;
    /// Whether the item is a background page.
    fn background(&self) -> bool {
        false
    }
}

// ------------------------------------------------------------------------------------------------------------ the content types

/// Writes `doc` from the model alone: from `Document::parts`, `Document::vsdx`, the extension slots, and the part names and relationship ids of
/// pages and masters.
///
/// * Every **held part**, from the bytes the model holds (written from the `Arc`, never copied), under its name, with its type and the
///   relationships from it as they were.
/// * Every **relationship row** the model holds, with its `Id`, type, target and mode, and the rows for the parts the writer makes (a page, a
///   master, a picture, a theme, a window, a solution), **never reusing an `Id` or a part name that a held row or part has, compared ASCII
///   case-insensitively as OPC compares them**. A row from a part that is not written (a deleted page's) is dropped, and so is an embedded object
///   that only such a row reached. **Every name a part of the model goes by is reserved before the writer names a part of its own** (the part of
///   each page, master and theme, the source and the internal target of each held row, the name of each picture a shape names a relationship
///   to), so that a page added after another was taken out is given none of the rows of the other's part, and a picture that was there is not
///   renamed. **A part's rows are the rows of the name its page or master had**: a page written under another name carries its rows to it, their
///   targets taken to where they lead. **The rows of a page to the masters its shapes use and to its background page are made from the model**
///   (`model.rs`, `sync_rels`): a missing one is made, one to a part that is not written goes, and those the model does not explain (to a master
///   no shape uses, to a background page that is not the page's) are the file's own while the drawing is as it was read, and are made from the
///   model after an edit.
/// * The **document part, the indexes and the page and master parts**, with the elements and attributes of every place the reader types and
///   gives no field to (the `vsdx` side of each slot, `unheld.rs`) put back where they were; a page's part under the name it had
///   (`Page::part_name`) and its row under the id it had (`Page::rel_id`); a part that two pages name written once while their content is the
///   same (each gets a part of its own once one of them differs).
/// * The **properties** (`core`, `app` and `custom`) from the fields of `DocProps` and what the parts held beside them, and `windows.xml` as it
///   was held.
/// * The **content types**: a row for each part, a `Default` for a part whose type its extension gives (a picture, a `.bin` part, a type that is
///   no XML) and an `Override` for the others, a `Default` for every extension that a `Default` the model holds names (one
///   that no part relied on is held too: it says that every part of its extension had an `Override`), and the rows the model holds beside them.
///   **The choice between the two is not recorded in the model**, so a package that types a part the other way gives a row more and a row
///   less; the content check says so, and the sample-file run measures how often.
///
/// What a save may change is [`WriteOptions::content_unchanged`]'s. **A signature's parts are kept**, and the save says they no longer match. A
/// VBA project goes only into a macro-enabled type. Parts, rows, names and ids are looked at once each (`work::model_*`): a map of the held rows
/// by source, a map of the names in use, and one walk up the numbers for each kind of name. What the held parts and rows would be charged by the
/// read-back is counted before anything is made, and a model past a cap the reader holds a package to is refused in words.
pub(in crate::write) fn write(doc: &Document, options: &WriteOptions) -> R<Written> {
    // **The page names are the ones the program that opens the file keeps** (`page_names.rs`): a model has no file to compare with, so every page is looked at.
    let kept = crate::pages::names::keep_page_names(doc, None);
    let doc = kept.as_ref().map_or(doc, |k| &k.doc);
    // A page given a new name is a change of the content: the bookkeeping of an unedited visit (the program's name, the thumbnail) is not kept for it.
    let edited_options;
    let options = if kept.is_some() && options.content_unchanged {
        edited_options = WriteOptions { content_unchanged: false, ..options.clone() };
        &edited_options
    } else {
        options
    };
    let mut book = Book::new(doc, options);
    if let Some(words) = kept.as_ref().filter(|k| !k.renamed.is_empty()).map(crate::pages::names::KeptNames::words) {
        book.warn(words);
    }
    book.plan()?;
    book.emit()
}

// ------------------------------------------------------------------------------------------------------------ the checks of rows
