//! What the reader says to the file a save is about to write, asked before it is written (a model of masters may pass the writer's node check and
//! still make a file the reader refuses for its items, which DiaCraft could not open again).

use crate::error::{LimitKind, OdgError};
use crate::ext::docfile::Native;
use crate::ext::docfile::apply_to;
use crate::ext::docfile::read_group_entries;
use crate::read::Reader;
use crate::write::WriteError;
use diacraft_container::xml::El;
use diacraft_doc::{Document, Page, SharedVec, Style};
use std::sync::Arc;

/// The words of the refusal of a file that costs the reader more items than it has.
pub(crate) const WORDS_READER_ITEMS: &str =
    "items to read DiaCraft's document file with (the reader's items for a drawing, less what the rest of the file takes)";

/// The words of the refusal of a file the reader refuses for another cap.
const WORDS_READER_REFUSES: &str = "a document file that the reader would refuse";

/// What the reader says to the file a save is about to write, asked before it is written (a model of masters may pass the writer's
/// node check and still make a file the reader refuses for its items, which DiaCraft could not open again).
///
/// **The reader's own functions read it**: the bytes are charged, the entries for groups are read, and the rest is read over a document of the pages and styles the file's markup gives
/// ([`Native::after`]), by [`apply_to`] without keeping the masters, so that a master is read, charged and let go, one at a time, and the file is refused where the reader would
/// refuse it and for the reason it would give: the reader's items (what is left of them once the rest of the file has had its own, `room`), the shapes and the cells it may count,
/// the pictures' bytes, and the number of masters, themes and colours. A change to what the reader charges is a change to this check, and the two cannot differ.
pub(super) struct ReadCheck<'a> {
    pub(super) doc: &'a Document,
    pub(super) after: &'a Native,
    /// The items a read of the file has left for the document file.
    pub(super) room: u64,
    /// The items the reader charges for the walk of the pages' shapes that maps their links to the style sheets, which the document of the markup alone does not hold the shapes of.
    pub(super) walk: u64,
}

impl ReadCheck<'_> {
    /// The document the reader has when it reads the file over the markup: the pages and the style sheets as the markup gives them after the save, and nothing else.
    fn scratch(&self) -> Document {
        let mut scratch = Document::empty();
        scratch.sheet = Arc::clone(&self.after.sheet);
        scratch.pages = SharedVec::from_vec(
            self.doc
                .pages
                .iter()
                .zip(self.after.pages.iter())
                .map(|(model, native)| {
                    let mut page = Page::new(native.id, &model.name);
                    page.name_u.clone_from(&native.name_u);
                    page.sheet = Arc::clone(&native.sheet);
                    page.back_page = model.back_page;
                    page.background = model.background;
                    Arc::new(page)
                })
                .collect(),
        );
        scratch.styles = SharedVec::from_vec(
            self.doc
                .styles
                .iter()
                .zip(self.after.styles.iter())
                .map(|(model, native)| {
                    Arc::new(Style {
                        id: model.id,
                        name: model.name.clone(),
                        name_u: native.name_u.clone(),
                        sheet: Arc::clone(&native.sheet),
                        ..Style::default()
                    })
                })
                .collect(),
        );
        scratch
    }

    /// Reads the file of `len` bytes whose tree is `root` as the reader reads it, within the items `room` leaves it: refused in words where the reader refuses it.
    pub(super) fn reads(&self, root: &mut El, len: usize, limits: &crate::Limits) -> Result<(), WriteError> {
        let scoped = crate::Limits { max_items: usize::try_from(self.room).unwrap_or(usize::MAX), ..limits.clone() };
        let mut r = Reader::new(&scoped);
        let refused = |e: OdgError| match e {
            OdgError::Limit { kind: LimitKind::Items, .. } => WriteError::Limit { what: WORDS_READER_ITEMS, max: self.room },
            OdgError::TooComplex { what, max } => WriteError::Limit { what, max },
            _ => WriteError::Unsupported(WORDS_READER_REFUSES),
        };
        r.take_model_bytes(len).map_err(refused)?;
        r.take_items(usize::try_from(self.walk).unwrap_or(usize::MAX)).map_err(refused)?;
        drop(read_group_entries(&mut r, root).map_err(refused)?);
        let mut scratch = self.scratch();
        r.master_pages = self.after.masters.iter().map(|(&at, (name, _))| (name.clone(), at)).collect();
        apply_to(&mut r, &mut scratch, Some(root), false).map_err(refused)?;
        Ok(())
    }
}
