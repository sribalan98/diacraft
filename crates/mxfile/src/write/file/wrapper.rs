//! The wrapper a cell is in when it holds more than its `mxCell` does (W-R8): the attributes of a `UserObject`, for a shape, a connector and a layer.

use super::{FileWriteError, Out, Wrapper};

impl Out<'_> {
    /// `label`, `tooltip`, `link`, `linkTarget`, `placeholders`, `tags` and the properties, in this order (W-R8).
    pub(super) fn wrapper_attributes(&mut self, label: &str, link: Option<&str>, wrapper: &Wrapper) -> Result<(), FileWriteError> {
        self.attr("label", label)?;
        if let Some(tooltip) = &wrapper.tooltip {
            self.attr("tooltip", tooltip)?;
        }
        if let Some(link) = link {
            self.attr("link", link)?;
            if wrapper.link_new_window {
                self.attr("linkTarget", "_blank")?;
            }
        }
        if wrapper.placeholders {
            self.attr("placeholders", "1")?;
        }
        if let Some(tags) = tags(wrapper) {
            self.attr("tags", tags)?;
        }
        self.properties(&wrapper.properties)
    }
}

/// Whether a cell needs its wrapper: it has a link or any of the things a wrapper holds.
pub(super) fn needed(link: Option<&str>, wrapper: &Wrapper) -> bool {
    link.is_some() || wrapper.tooltip.is_some() || wrapper.placeholders || tags(wrapper).is_some() || !wrapper.properties.is_empty()
}

/// The wrapper's `tags` when they are not empty.
fn tags(wrapper: &Wrapper) -> Option<&str> {
    wrapper.tags.as_deref().filter(|tags| !tags.is_empty())
}
