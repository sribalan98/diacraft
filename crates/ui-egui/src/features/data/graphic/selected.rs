//! What the gallery works on: the shapes selected and what the first one has.

use super::{COLOUR_TILES, Listing};

/// What the gallery works on: the shapes selected and what the first one has.
#[derive(Default)]
pub(super) struct Selected {
    pub(super) page: Option<u32>,
    pub(super) ids: Vec<u32>,
    /// The id of the design (one of the eleven) the first shape selected has.
    pub(super) design: Option<String>,
    /// Whether a shape selected has a design or a data graphic of the drawing.
    pub(super) has_graphic: bool,
    /// The data graphic of the drawing the first shape selected has.
    pub(super) graphic: Option<String>,
}

impl Selected {
    /// The method of the Color by Value item of `label` that the first shape selected has, as the commands say it.
    pub(super) fn colouring_of(&self, listing: &Listing, label: &str) -> Option<&'static str> {
        let braced = format!("{{{label}}}");
        let found = self.graphic.as_deref().and_then(|name| listing.graphics.iter().find(|g| g.name.eq_ignore_ascii_case(name)))?;
        let item = found.json["items"].as_array()?.iter().find(|i| i["type"] == "color_by_value" && i["field"] == braced.as_str())?;
        COLOUR_TILES.iter().map(|(method, _)| *method).find(|method| item["coloring_method"] == *method)
    }
}
