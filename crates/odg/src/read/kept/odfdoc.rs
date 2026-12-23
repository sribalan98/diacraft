//! The document's own ODF data, held as the reader goes (`docs/diacraft-format.md` 3.15): the named definitions of
//! `office:styles`, the layer set, the style elements no style sheet is made of, and the units. It ends in `Document.ext.odf` ([`finish`]).
//!
//! A definition is held as written, in file order, at most [`MAX_DEFINITIONS`](diacraft_doc::MAX_DEFINITIONS) of each family: a file with more is
//! refused (`TooComplex`), since a cut would lose what the `.diacraft` copy must keep. The layer set is held whole and in order, the producers' five
//! included. A kept style's family is `<container>:<kind>`, `styles.xml`'s first, and the container says the part
//! (for a flat drawing, the part of what names the style: [`place_by_use`]); an automatic style of the graphic, paragraph or text family is kept
//! as what no cell reads, and one that nothing names is kept whole (`StyleSet::hold_unused`). `units` holds the unit of a length that no cell spells
//! (a `px` length, or one written in another unit than the cell that takes its value), by the attribute's name as written. **Cost**: each element is
//! charged before it is copied (`shapes::element_cost`), and a definition or a kept style is one item more; nothing is walked for each shape.
mod container;
mod doc_data;
mod flat_parts;

use std::collections::HashSet;

use crate::error::OdgError;
use crate::package::Package;
use crate::read::{Reader, cost};
pub(crate) use container::Container;
pub(crate) use doc_data::{DocData, StylePieces};
pub(crate) use flat_parts::{FlatContainers, OTHER, kind_named, kind_of, place_by_use};

/// Ends the document's ODF data: the fill images' bytes are read, and what was gathered goes into the document's slot (`Document.ext.odf`), charged before the slot is made.
/// A document that holds none has no slot. Gives the names of the package entries a fill image's bytes are, which are not also parts of the model.
pub(crate) fn finish(
    r: &mut Reader,
    doc: &mut diacraft_doc::Document,
    mut data: DocData,
    package: Option<&Package>,
) -> Result<HashSet<String>, OdgError> {
    let entries = data.load_fill_images(r, package)?;
    if data.definitions.is_empty() && data.styles.is_empty() && data.layers.is_empty() {
        return Ok(entries);
    }
    r.take_items(cost::EXT_DOC)?;
    let slot = &mut doc.ext.make_mut().odf;
    slot.definitions = data.definitions;
    slot.styles = data.styles;
    slot.layers = data.layers;
    Ok(entries)
}
