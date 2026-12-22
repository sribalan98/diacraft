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
