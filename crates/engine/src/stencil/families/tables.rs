//! The families `cargo xtask stencil-tables` writes from `/`: generated code, never split or edited by hand (the tables crate takes this folder whole).

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_business_org;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_business_process;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_business_visual;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_cloud;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_drawing_aids;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_engineering_electrical;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_engineering_process;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_extras;
pub(in crate::stencil) mod family_flowchart;
pub(in crate::stencil) mod family_general;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_icons;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_infographics;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_kubernetes;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_maps_building;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_maps_services;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_maps_site;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_network;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_schedule;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_software_icons;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_software_notation;
#[cfg(feature = "stencil-tables")]
pub(crate) mod family_software_systems;
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod family_wireframe;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/families/tables/tests.rs"]
mod tests;
