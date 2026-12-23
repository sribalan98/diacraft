//! What stands in a list or an item beside its paragraphs, put in the element of the list or the item as the model holds it.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{RawNode, read_here};

use super::ParaOdf;
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::shapes::{element_cost, raw_element_in};
use crate::read::values::names::Names;

/// Items the instruction costs that stands for the children read between two that are kept: the node, its target and its count.
pub(super) const READ_HERE: usize = 6;

/// Which of the two elements of a level.
#[derive(Clone, Copy)]
pub(super) enum Of {
    List,
    Item,
}

/// What stands in a list or an item beside the paragraphs read in it: each child that gave none, with how many that gave one stood between it and the one kept before it.
#[derive(Default)]
pub(super) struct Beside<'t> {
    read: usize,
    kept: Vec<(usize, &'t El)>,
}

impl<'t> Beside<'t> {
    /// The next child, `child`, which gave a paragraph of the text (`read`) or none.
    pub(super) fn child(&mut self, r: &mut Reader, child: &'t El, read: bool) -> Result<(), OdgError> {
        if read {
            self.read = self.read.saturating_add(1);
            return Ok(());
        }
        r.take_items(1)?;
        self.kept.push((std::mem::take(&mut self.read), child));
        Ok(())
    }
}

/// Puts what stood `beside` the paragraphs of a list or an item (`of`) at the depth `level` in the element of it that its first paragraph, `first`, holds: whole, in order, with the children that were
/// read between two of them said by their count. A list or an item with no paragraph has none to hold it: it is what stands beside those of the element round it.
pub(super) fn put_beside(
    r: &mut Reader,
    names: &Names<'_>,
    first: Option<&mut ParaOdf>,
    (level, of): (usize, Of),
    beside: Beside<'_>,
) -> Result<(), OdgError> {
    let Some(open) = first.and_then(|para| para.levels.get_mut(level)).filter(|_| !beside.kept.is_empty()) else { return Ok(()) };
    let shell = match of {
        Of::List => open.list.as_mut(),
        Of::Item => open.item.as_mut(),
    };
    let Some(shell) = shell.map(Arc::make_mut) else { return Ok(()) };
    r.keep_n("text_element", beside.kept.len() as u64);
    for (read, child) in beside.kept {
        if read > 0 {
            r.take_items(READ_HERE)?;
            shell.children.push(read_here(read));
        }
        r.take_items(element_cost(child))?;
        shell.children.push(RawNode::Element(raw_element_in(r, names, child)?));
    }
    Ok(())
}
