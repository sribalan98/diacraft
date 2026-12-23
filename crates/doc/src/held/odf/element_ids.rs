//! The names of elements among what a shape holds of the file it was read from. A name is one element's: a copy of the shape, or of a hyperlink round it, is another element.

use crate::held::odf::OdfShape;
use crate::parts::package::Ext;
use crate::sheet::raw::RawAttrs;

/// The attributes that name one element of a file (`xml:id`, and ODF 1.0's `draw:id`).
pub const ELEMENT_IDS: [&str; 2] = ["xml:id", "draw:id"];

fn has_ids(raw: &RawAttrs) -> bool {
    ELEMENT_IDS.iter().any(|id| raw.get(id).is_some())
}

/// `raw` without the names of its element ([`ELEMENT_IDS`]): the very list when it holds none.
pub fn without_element_ids(raw: &RawAttrs) -> RawAttrs {
    if !has_ids(raw) {
        return raw.clone();
    }
    RawAttrs::from_pairs(raw.iter().filter(|(name, _)| !ELEMENT_IDS.contains(name)))
}

/// What a copy of a shape has of the shape's slot: all of it but the names of elements ([`ELEMENT_IDS`]), that of the shape's own element among its attributes and those of the hyperlinks
/// round it among its held values. The rest is shared with the shape.
pub fn ext_without_element_ids(ext: &Ext<OdfShape>) -> Ext<OdfShape> {
    let mut out = ext.clone();
    if ext.get().is_some_and(|data| has_ids(&data.odf.kept.raw) || data.odf.held.iter().any(|held| has_ids(&held.attrs))) {
        let odf = &mut out.make_mut().odf;
        odf.kept.raw = without_element_ids(&odf.kept.raw);
        for held in &mut odf.held {
            held.attrs = without_element_ids(&held.attrs);
        }
    }
    out
}
