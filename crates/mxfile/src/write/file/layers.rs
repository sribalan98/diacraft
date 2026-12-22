//! The layer cells of a page (W-R6, M-OUT-LAYER): an `mxCell` for each layer, in a wrapper when the layer holds data.

use super::wrapper::needed;
use super::{FileWriteError, Layer, Out};

impl Out<'_> {
    /// The layers, or the one layer of a page that names none.
    pub(super) fn layers(&mut self, layers: &[Layer]) -> Result<(), FileWriteError> {
        if layers.is_empty() {
            self.open("mxCell")?;
            self.attr("id", "1")?;
            self.attr("parent", "0")?;
            return self.raw("/>");
        }
        for layer in layers {
            self.layer(layer)?;
        }
        Ok(())
    }

    fn layer(&mut self, layer: &Layer) -> Result<(), FileWriteError> {
        let wrapped = needed(layer.link.as_deref(), &layer.wrapper);
        if wrapped {
            self.open("UserObject")?;
            self.wrapper_attributes(&layer.name, layer.link.as_deref(), &layer.wrapper)?;
            self.attr("id", &layer.id)?;
            self.raw(">")?;
            self.open("mxCell")?;
        } else {
            self.open("mxCell")?;
            self.attr("id", &layer.id)?;
            if !layer.name.is_empty() {
                self.attr("value", &layer.name)?;
            }
        }
        if layer.locked {
            self.attr("style", "locked=1;")?;
        }
        self.attr("parent", "0")?;
        if !layer.visible {
            self.attr("visible", "0")?;
        }
        self.raw("/>")?;
        if wrapped {
            self.raw("</UserObject>")?;
        }
        Ok(())
    }
}
