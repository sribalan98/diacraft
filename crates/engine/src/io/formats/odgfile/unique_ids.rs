//! A shape of a page that repeats the `ID` of another gets one of its own before the drawing is saved as an `.odg` (`docs/commands/file.md`): the file tells its elements apart by the `ID`, as every
//! command and formula does, which finds the first shape alone. The session's drawing takes the same `ID`s once the file is written.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Page, Shape, ShapeList};

use crate::across::hold::rewrite_list;
use crate::across::{MAX_STEPS, TOO_BIG};

/// The `ID`s of one page: those met so far, those any shape has, and the next one to try.
struct PageIds {
    met: HashSet<u32>,
    taken: HashSet<u32>,
    next: u32,
}

impl PageIds {
    /// The `ID`s of the live shapes of `list`, or `None` when no two are the same.
    fn repeated(list: &ShapeList, steps: &mut u64) -> Result<Option<PageIds>, &'static str> {
        let (mut taken, mut repeats, mut most) = (HashSet::new(), false, 0);
        for (shape, _) in list.walk() {
            *steps = steps.saturating_add(1);
            if *steps > MAX_STEPS {
                return Err(TOO_BIG);
            }
            if !shape.del {
                repeats |= !taken.insert(shape.id);
                most = shape.id.max(most);
            }
        }
        Ok(repeats.then(|| PageIds { met: HashSet::new(), taken, next: most.saturating_add(1) }))
    }

    /// An `ID` no shape of the page has: the first past the greatest, or the first free one when that is the last of all. (The greatest number of all is no shape's: files give it to each marker of a
    /// deleted member.)
    fn free(&mut self) -> Option<u32> {
        let id = (self.next..u32::MAX).chain(1..self.next).find(|id| !self.taken.contains(id))?;
        self.taken.insert(id);
        self.next = id.saturating_add(1);
        Some(id)
    }

    /// The shape with an `ID` of its own, when a shape before it on the page has the one it holds.
    fn own(&mut self, shape: &Shape) -> Option<Shape> {
        if shape.del || self.met.insert(shape.id) {
            return None;
        }
        let id = self.free()?;
        self.met.insert(id);
        Some(Shape { id, ..shape.clone() })
    }
}

/// The drawing with an `ID` of its own for each shape that repeats one of its page, in the order of the page (a shape before its members, and those before the next shape), and how many got one;
/// `None` when no shape repeats one. `Err` for a drawing too deep or too big to go through.
fn with_own_ids(doc: &Document) -> Result<Option<(Document, usize)>, &'static str> {
    let (mut out, mut given, mut steps) = (None, 0usize, 0u64);
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(mut ids) = PageIds::repeated(&page.shapes, &mut steps)? else { continue };
        let changed = rewrite_list(
            &page.shapes,
            &mut |shape| {
                let own = ids.own(shape);
                given = given.saturating_add(usize::from(own.is_some()));
                own
            },
            &mut steps,
        )?;
        if let Some(shapes) = changed {
            // (`at` is a place in the list.)
            let _ = out.get_or_insert_with(|| doc.clone()).pages.set(at, Arc::new(Page { shapes, ..Page::clone(page) }));
        }
    }
    Ok(out.map(|doc| (doc, given)))
}

/// The drawing as it is saved ([`with_own_ids`]), and what the save says when shapes got an `ID` of their own.
pub(crate) fn settled(doc: Arc<Document>) -> Result<(Arc<Document>, Option<String>), &'static str> {
    Ok(match with_own_ids(&doc)? {
        Some((mended, given)) => (Arc::new(mended), Some(words(given))),
        None => (doc, None),
    })
}

/// What a save says of the shapes that got an `ID` of their own.
fn words(given: usize) -> String {
    let (shapes, were) = if given == 1 { ("shape", "was") } else { ("shapes", "were") };
    format!(
        "{given} {shapes} repeated the ID of another shape of the page and {were} given a new one: a formula or a connection that names the ID goes on naming the first shape"
    )
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/unique_ids/tests.rs"]
mod tests;
