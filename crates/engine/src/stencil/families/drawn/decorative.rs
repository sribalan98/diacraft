//! The masters of Decorative Shapes (`decorative`, series 4): the observed 17 figures drawn by DiaCraft in code, and
//! DiaCraft's own 8-Point Star and Burst after them. The lightning bolt keeps its identity; the heart and the up ribbon (the former Ribbon) have new ones and are still known by their
//! old ones (`meta.rs`); the 5-Point and 6-Point Stars and the Cross moved to Basic Shapes and are found here by their former ids and names (`family_general.rs`). The 8-Point Star's and the Burst's vertices alternate the stated radii at equal
//! angular steps.

pub(in crate::stencil) mod draw;
pub(in crate::stencil) mod facts;
mod masters;

pub(in crate::stencil) use masters::MASTERS;
