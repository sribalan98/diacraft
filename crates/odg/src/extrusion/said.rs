//! What the markup of one shape says, for [`cells_of`].

use crate::extrusion::Name;
use crate::extrusion::plain_number;
use crate::read::values::names::Ns;

/// What the markup of one shape says, for [`cells_of`].
pub(crate) struct Said<'a> {
    /// The value of an attribute of the geometry, or of the style's `draw:secondary-fill-color`.
    pub value: &'a dyn Fn(Name) -> Option<String>,
    /// The shape's fill colour, for sides that have none of their own.
    pub fill: Option<&'a str>,
    /// The shape's larger side, in inches.
    pub side: f64,
    /// The bevel heights that are in the depth, in inches.
    pub heights: f64,
}

impl Said<'_> {
    pub(super) fn get(&self, ns: Ns, local: &'static str) -> Option<String> {
        (self.value)((ns, local))
    }

    pub(super) fn flag(&self, local: &'static str, otherwise: bool) -> bool {
        self.get(Ns::Draw, local).as_deref().and_then(crate::read::values::units::boolean).unwrap_or(otherwise)
    }

    /// A percentage, as its number.
    pub(super) fn share(&self, local: &'static str) -> Option<f64> {
        self.get(Ns::Draw, local).and_then(|text| plain_number(text.trim().trim_end_matches('%')))
    }
}
