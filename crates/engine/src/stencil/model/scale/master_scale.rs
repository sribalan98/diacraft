//! A master whose scale differs from its stencil's, or whose size the table says, by its id within the stencil (`door`, `room-measure`: compared as a lookup compares, letter case aside and a hyphen as an underscore).

use super::Extent;
use super::unit_scale::UnitScale;

/// A master whose scale differs from its stencil's, or whose size the table says, by its id within the stencil (`door`, `room-measure`: compared as a lookup compares, letter case aside and a
/// hyphen as an underscore).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MasterScale {
    pub master: &'static str,
    /// The metric scale, `None` for the stencil's.
    pub metric: Option<UnitScale>,
    /// The US scale, `None` for the stencil's.
    pub us: Option<UnitScale>,
    /// The metric size the master is built at, in the basis of its scale, in millimetres, where the table says it (a master whose blank-page drop is not its size on paper).
    pub metric_size: Option<Extent>,
    /// The US size, in the basis of its scale, in millimetres, where a source gives it (a template drop).
    pub us_size: Option<Extent>,
}

impl MasterScale {
    /// A master that is as its stencil says: the base of a row.
    pub(crate) const fn of(master: &'static str) -> MasterScale {
        MasterScale { master, metric: None, us: None, metric_size: None, us_size: None }
    }

    /// The master at its own metric scale.
    pub(crate) const fn metric(self, scale: UnitScale) -> MasterScale {
        MasterScale { metric: Some(scale), ..self }
    }

    /// The master at its own US scale.
    pub(crate) const fn us(self, scale: UnitScale) -> MasterScale {
        MasterScale { us: Some(scale), ..self }
    }

    /// The metric size the master is built at, in millimetres.
    pub(crate) const fn metric_size(self, size: Extent) -> MasterScale {
        MasterScale { metric_size: Some(size), ..self }
    }

    /// The US size the master is built at, in millimetres.
    pub(crate) const fn us_size(self, size: Extent) -> MasterScale {
        MasterScale { us_size: Some(size), ..self }
    }
}
