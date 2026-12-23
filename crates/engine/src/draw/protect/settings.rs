//! The boxes of Protect Document, which the drawing's settings hold.

use diacraft_doc::{Document, RawNode};

/// The name of the element of a drawing's settings that holds the boxes.
const SETTINGS: &str = "DocumentSettings";

/// Whether the box `word` of Protect Document is on: the settings' element of that name holds 1 (or `true`). A drawing that holds no such element has it off.
pub(crate) fn box_is_on(doc: &Document, word: &str) -> bool {
    doc.passthrough.iter().any(|placed| match &placed.node {
        RawNode::Element(settings) if local(&settings.name) == SETTINGS => settings.children.iter().any(|child| match child {
            RawNode::Element(el) if local(&el.name) == word => {
                let text: String = el.children.iter().filter_map(|n| if let RawNode::Text(t) = n { Some(&**t) } else { None }).collect();
                let value = text.trim();
                value.eq_ignore_ascii_case("true") || value.parse::<f64>().is_ok_and(|n| n != 0.0 && n.is_finite())
            }
            _ => false,
        }),
        _ => false,
    })
}

fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}
