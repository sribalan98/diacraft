//! Gane-Sarson (`gane-sarson`, GUID series 6): the four masters of the reference stencil, whose descriptors, facts and figures are the
//! family's (`family_software_notation`). They keep their ids, GUIDs and ordinals; Process, Interface and Data Store have no connection points now.

use crate::stencil::MasterSpec;
use crate::stencil::family_software_notation::masters;

/// The masters in the order the Shapes window lists them.
pub(in crate::stencil) static MASTERS: [MasterSpec; 4] =
    [masters::GANE_SARSON_INTERFACE, masters::GANE_SARSON_PROCESS, masters::GANE_SARSON_DATA_STORE, masters::GANE_SARSON_DATA_FLOW];
