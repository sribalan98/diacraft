//! The UML stencils: activity, class, component, sequence, state machine and use case.

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod uml_activity;
#[cfg(feature = "stencil-tables")]
pub(crate) mod uml_class;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod uml_component;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod uml_sequence;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod uml_state;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod uml_usecase;

#[cfg(feature = "stencil-tables")]
use crate::stencil::{ConnectorLook, MasterSpec, More, Outline};

#[cfg(feature = "stencil-tables")]
/// A one-dimensional master: 1.5 inches long.
pub(super) const fn line(series: u16, id: &'static str, name: &'static str, ordinal: u16, look: ConnectorLook, more: &'static More) -> MasterSpec {
    MasterSpec { id, name, width: 1.5, height: 0.0, identity: (series, ordinal), outline: Outline::Connector(look), points: &[], more }
}
