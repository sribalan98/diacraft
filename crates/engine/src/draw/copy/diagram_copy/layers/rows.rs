//! The rows of a page's Shape Data that belong to its layers: the ones the reader named `drawio_layer_…` and labelled `<layer>: <attribute>` go back to the wrapper of
//! that layer. A row whose layer is not on the page, one renamed or removed since the open, stays a row of the page's own data and is written as one, so that nothing is lost. A row
//! the person made is the page's too, whatever its label says.

use std::collections::HashMap;

use diacraft_mxfile::write_file::{LAYER_ROW_PREFIX, Layer};

use super::super::data::web_link;

/// The layers of the page a write is making, and what it takes back for them.
pub(in crate::draw::copy::diagram_copy) struct LayerRows<'a> {
    layers: &'a mut [Layer],
    by_name: HashMap<String, usize>,
    /// Links that have no place in the file.
    pub(in crate::draw::copy::diagram_copy) links_dropped: u32,
}

impl<'a> LayerRows<'a> {
    pub(in crate::draw::copy::diagram_copy) fn new(layers: &'a mut [Layer]) -> LayerRows<'a> {
        let mut by_name = HashMap::new();
        // The unnamed layer of the shapes on none holds no rows.
        for (at, layer) in layers.iter().enumerate().filter(|(_, layer)| !layer.name.is_empty()) {
            by_name.entry(layer.name.clone()).or_insert(at);
        }
        LayerRows { layers, by_name, links_dropped: 0 }
    }

    /// Gives the row `name`, labelled `label`, with `value` to the layer its label names. False when the row is no layer's. The file's writer holds a property's name (W-R9).
    pub(in crate::draw::copy::diagram_copy) fn take(&mut self, name: &str, label: &str, value: &str) -> bool {
        if !name.starts_with(LAYER_ROW_PREFIX) {
            return false;
        }
        let Some((layer, attribute)) = label.rsplit_once(": ") else { return false };
        let Some(held) = self.by_name.get(layer).and_then(|at| self.layers.get_mut(*at)) else { return false };
        let filled = !value.is_empty();
        let wrapper = &mut held.wrapper;
        match attribute {
            "tags" if wrapper.tags.is_none() => wrapper.tags = filled.then(|| value.to_owned()),
            "tooltip" if wrapper.tooltip.is_none() => wrapper.tooltip = filled.then(|| value.to_owned()),
            "link" if held.link.is_none() => {
                held.link = web_link(value);
                if filled && held.link.is_none() {
                    self.links_dropped = self.links_dropped.saturating_add(1);
                }
            }
            "linkTarget" => wrapper.link_new_window = value == "_blank",
            "placeholders" => wrapper.placeholders = value == "1",
            _ => wrapper.properties.push((attribute.to_owned(), value.to_owned())),
        }
        true
    }
}
