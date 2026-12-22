//! The families drawn in code: the first batches, the galleries, the garden, residential and workflow families, and the icon sets.

pub mod iconset;
pub mod xfunc;

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod arrows;
pub(in crate::stencil) mod basic;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod bpmn;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod c4;
pub(in crate::stencil) mod callout;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod chen;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod cloud;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod computers;
pub(crate) mod container;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod crows_foot;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod decorative;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod embellishments;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_galleries;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_garden;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_residential;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_workflow;
pub(in crate::stencil) mod flowchart;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod gane_sarson;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod network;
pub(crate) mod orgchart;
pub(crate) mod swimlane;
pub(in crate::stencil) mod uml;
