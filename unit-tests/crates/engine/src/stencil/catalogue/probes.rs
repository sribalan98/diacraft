//! Probes of the catalogue for the tests of other modules: what the families of a catalogue are.

use super::Catalogue;
use crate::stencil::family::Family;

impl Catalogue {
    /// The families of the catalogue.
    pub(in crate::stencil) fn families(&self) -> &'static [&'static Family] {
        self.families
    }
}
