//! Faults a test asks for, as shipped: none.

use diacraft_doc::ShapeRef;

use crate::cells::read::Cx;

pub(crate) fn strike_page(_cx: &Cx<'_, '_>) {}

pub(crate) fn strike_enter(_cx: &Cx<'_, '_>, _shape: u32) {}

pub(crate) fn strike_draw(_cx: &Cx<'_, '_>, _shape: u32) {}

pub(crate) fn strike_in_layer(_cx: &Cx<'_, '_>, _at: &ShapeRef) {}

pub(crate) fn strike_band(_width: u16, _first: u16) {}

pub(crate) fn strike_share(_width: u16, _first: usize) {}
