//! The lists round a paragraph as the model holds them: the element of each list and each item, held by the first paragraph in it.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{OdfListLevel, RawAttrs, RawElement};

use super::State;
use crate::error::OdgError;
use crate::read::elements::shapes::{bind_locals, element_cost, raw_element_in};
use crate::read::values::names::Names;
use crate::read::{ITEM_BYTES, Reader, cost};

/// A list the reader is in: the elements of it that no paragraph has yet taken.
pub(in crate::read::elements::text) struct OpenLevel {
    list: Arc<RawElement>,
    item: Option<Arc<RawElement>>,
    list_fresh: bool,
    item_fresh: bool,
}

impl OpenLevel {
    /// A list just opened, whose element is `list`.
    pub(super) fn of(list: Arc<RawElement>) -> OpenLevel {
        OpenLevel { list, item: None, list_fresh: true, item_fresh: false }
    }

    /// Opens the item `item` of the list, or, with none, closes the one open.
    pub(super) fn set_item(&mut self, item: Option<Arc<RawElement>>) {
        self.item_fresh = item.is_some();
        self.item = item;
    }
}

/// The element `el` as the model holds the element of a paragraph, a list or a run: its name and attributes as written but `skip`, the name as written of the style name a
/// `style` of the record holds, and none of its children. Charged before it is made.
pub(super) fn shell(r: &mut Reader, names: &Names<'_>, el: &El, skip: Option<&str>) -> Result<Arc<RawElement>, OdgError> {
    let kept = || el.attrs.iter().filter(|(k, _)| Some(k.as_str()) != skip);
    let (mut items, mut bytes) = (3usize, el.name.len());
    for (k, v) in kept() {
        items = items.saturating_add(2);
        bytes = bytes.saturating_add(k.len()).saturating_add(v.len());
    }
    r.take_items(items.saturating_add(cost::text(bytes).div_ceil(ITEM_BYTES)))?;
    let mut made = RawElement {
        name: Arc::from(el.name.as_str()),
        attrs: RawAttrs::from_pairs(kept().map(|(k, v)| (k.as_str(), v.as_str()))),
        children: Vec::new(),
    };
    // The prefixes the element uses that an element above it declares on its own start tag are declared on the element.
    bind_locals(r, names, &mut made)?;
    Ok(Arc::new(made))
}

/// [`shell`] with everything in the element, for one whose characters the paragraph holds and whose other children nothing else does.
pub(super) fn whole(r: &mut Reader, names: &Names<'_>, el: &El) -> Result<Arc<RawElement>, OdgError> {
    r.keep_n("text_element", el.elements().count() as u64);
    r.take_items(element_cost(el))?;
    Ok(Arc::new(raw_element_in(r, names, el)?))
}

/// The lists round the paragraph about to be made, outermost first: each list and item **it opens** is held, and the others are `None`. Each element is then taken: the next
/// paragraph in it continues it. Charged before it is made.
pub(super) fn take_levels(r: &mut Reader, st: &mut State<'_>) -> Result<Vec<OdfListLevel>, OdgError> {
    if st.levels.is_empty() {
        return Ok(Vec::new());
    }
    r.take_items(st.levels.len().saturating_mul(cost::TEXT_LEVEL))?;
    let mut out = Vec::with_capacity(st.levels.len());
    for open in &mut st.levels {
        out.push(OdfListLevel {
            list: std::mem::take(&mut open.list_fresh).then(|| Arc::clone(&open.list)),
            item: if std::mem::take(&mut open.item_fresh) { open.item.clone() } else { None },
        });
    }
    Ok(out)
}
