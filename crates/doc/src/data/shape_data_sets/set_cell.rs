//! One cell of a field: an element named after the cell, whose `result` attribute is the value as text.

use super::{ShapeDataSetsError, attrs_with, element, other_attrs, qualified, read_children, split_name};
use crate::parts::package::Kept;
use crate::sheet::raw::RawElement;
use std::sync::Arc;

const RESULT: &str = "result";

/// One cell of a field: an element named after the cell, whose `result` attribute is the value as text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetCell {
    /// The local part of the element's name.
    pub name: Arc<str>,
    /// The prefix, with its colon, of a cell read in another one than the prefix of the drawing's element (empty for none): `None` for a cell in that prefix, which a cell made here is.
    pub(crate) prefix: Option<Arc<str>>,
    /// `None` for an element with no `result`.
    pub result: Option<Arc<str>>,
    /// The other attributes and the elements inside.
    pub kept: Kept,
}

impl SetCell {
    pub(super) fn read(el: &RawElement, root: &str) -> Result<SetCell, ShapeDataSetsError> {
        let (prefix, name) = split_name(&el.name);
        Ok(SetCell {
            name: Arc::from(name),
            prefix: (prefix != root).then(|| Arc::from(prefix)),
            result: el.attrs.get(RESULT).map(Arc::from),
            kept: Kept { raw: other_attrs(el, &[RESULT]), kept: read_children(el, |_| Ok(false))? },
        })
    }

    pub(super) fn write(&self, root: &str) -> RawElement {
        let result = self.result.as_deref().map(|r| [(RESULT, r)]);
        let result: &[(&str, &str)] = result.as_ref().map_or(&[], |r| &r[..]);
        element(&qualified(self.prefix.as_deref().unwrap_or(root), &self.name), attrs_with(result, &self.kept.raw), Vec::new(), &self.kept.kept)
    }
}
