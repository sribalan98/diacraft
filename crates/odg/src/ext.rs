//! DiaCraft's own data in a drawing: what ODF cannot say, on a shape's own automatic style (tier 2), in DiaCraft's document file and in the
//! `DiaCraft/` entries (`docs/diacraft-format.md` 7.3 to 7.5).
//!
//! * [`names`], [`payload`] and [`native`]: the attributes of tier 2, what they carry, and the rebuild tier 2 is measured against.
//! * [`fingerprint`] and [`tier3`]: the stamps of the native outputs, and the items another program's edit made stale.
//! * [`docfile`], [`body`], [`items`] and [`shell`]: the document file, its masters, and a VSDX file's data in it and in the `DiaCraft/` entries.
//! * [`last_break`]: the line break that ends a text, which no paragraph says.
//! * [`connects`]: the connections no element says as the drawing has them.
//! * [`odf14`] and [`member_positions`]: a style sheet's markup of an earlier ODF version, and where a group member was written.
//!
//! **Tier 2 is only what differs** from the rebuild. A read puts it over the rebuild: first the removals, then the
//! replacements.

pub(crate) mod body;
pub(crate) mod connects;
pub(crate) mod docfile;
pub(crate) mod fingerprint;
pub(crate) mod items;
pub(crate) mod last_break;
pub(crate) mod line_place;
pub(crate) mod member_positions;
pub(crate) mod names;
pub(crate) mod native;
pub(crate) mod odf14;
pub(crate) mod payload;
pub(crate) mod section_twins;
pub(crate) mod shell;
pub(crate) mod tier3;

/// Whether two shapes' texts are the same text to a save: the same parts. **The `.odg` data in a text's slot** (the style each paragraph and run named, with its stamps)
/// **is no part of it**: a text the model made has none, and the same text read from a file has some, and a save writes what the parts say. The markup nodes the reader kept whole
/// (`TextPart::OdfRaw`) are parts, and are compared.
pub(crate) fn text_same(a: Option<&std::sync::Arc<diacraft_doc::Text>>, b: Option<&std::sync::Arc<diacraft_doc::Text>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => std::sync::Arc::ptr_eq(x, y) || x.parts == y.parts,
        _ => false,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/ext/model_tags.rs"]
mod model_tags;
