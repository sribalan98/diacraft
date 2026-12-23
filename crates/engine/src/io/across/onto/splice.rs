//! Which save into a VSDX file writes its pages again.

/// Which save into a VSDX file writes its pages again, by what it does to the drawing's connectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(clippy::enum_variant_names, reason = "each variant names one of the command's saves")]
pub(crate) enum Splice {
    /// A save to another file.
    SaveAs,
    /// A save into the drawing's own file after a change.
    SaveChanged,
    /// A save into the drawing's own file with no change.
    SaveUnchanged,
}

impl Splice {
    /// The save a pair of the save command's flags asks for: a Save As, a Save after a change, or a Save with no change.
    pub(crate) fn of(save_as: bool, changed: bool) -> Splice {
        if save_as {
            Splice::SaveAs
        } else if changed {
            Splice::SaveChanged
        } else {
            Splice::SaveUnchanged
        }
    }

    /// Whether the save gives each whole-shape end that holds plain places its glue formulas.
    pub(super) fn glues(self) -> bool {
        matches!(self, Splice::SaveAs | Splice::SaveChanged)
    }

    /// Whether the save gives each connector that lacks them the cells that make the VSDX application route it.
    pub(super) fn routes(self) -> bool {
        matches!(self, Splice::SaveAs)
    }
}
