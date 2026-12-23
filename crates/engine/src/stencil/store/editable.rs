//! The stencils a person edits: the document a new stencil starts as, and the copy of a stencil that comes with DiaCraft or that is open to read only.
//!
//! An editable stencil is a side document of the session ([`crate::session`]) whose listing is made again from its document after each change ([`crate::Session::relist_stencil`]), so the
//! window's tiles, `shape.drop`, Quick Shapes and search read what it holds now. The listing passes over each master once, as opening does, and the answer lists at
//! most [`MAX_LISTED_MASTERS`] of them.

use diacraft_doc::Document;

use crate::draw::Problem;
use crate::error::{Result, failed, shown};
use crate::stencil::bring::Copying;
use crate::stencil::master_add::MAX_STENCIL_MASTERS;
use crate::stencil::{MAX_LISTED_MASTERS, MasterSpec, OpenedStencil, StencilSpec, Units, ensure_master_in};

/// The type a Save dialog offers first for a stencil that has no file yet, as the extension without its dot. A window reads it from here and from the answer of `stencil.new`, so one
/// constant says which type a new stencil is saved as.
pub(crate) const NEW_STENCIL_TYPE: &str = "diacraft-stencil";

/// A copy of a stencil as a document: what it holds, and how many masters it leaves out.
pub(crate) struct Copied {
    pub(crate) doc: Document,
    pub(crate) masters: usize,
    /// The masters a copy does not hold: those a drop answers with a report, a built group or a lane, which are code and not a drawing, and those a person does not see.
    pub(crate) left_out: usize,
}

/// The document a new stencil starts as: a blank drawing of `units`, which has no master and a page sheet in the units, as a stencil's one page row has.
///
/// # Errors
/// In words: the blank drawing could not be made.
pub(crate) fn blank(cmd: &str, units: Units) -> Result<Document> {
    crate::template::document(cmd, &crate::template::BLANK, crate::template::BLANK.start(units))
}

/// Whether a drop of the master makes more than a shape of it: a report, a group a rule builds, or the lanes and phases of a swimlane.
pub(crate) fn is_code(master: &MasterSpec) -> bool {
    master.report().is_some() || master.built_group().is_some() || crate::stencil::hooks::lays_lanes(master)
}

/// A copy of the built-in stencil `spec`: the masters a person sees, made in `units` as a drop makes them, into the document of a new stencil.
///
/// # Errors
/// In words: a master could not be had (`stencil_unavailable`, when its file is not here), or the document could not hold it.
pub(crate) fn copy_of_built_in(cmd: &str, spec: &StencilSpec, units: Units) -> Result<Copied> {
    let mut doc = blank(cmd, units)?;
    let mut masters = 0_usize;
    let mut left_out = spec.listed().filter(|m| m.is_hidden()).count();
    for master in spec.listed().filter(|m| !m.is_hidden()).take(MAX_LISTED_MASTERS) {
        if is_code(master) {
            left_out = left_out.saturating_add(1);
            continue;
        }
        ensure_master_in(&mut doc, master, units).map_err(|e| Problem::from(e).into_engine(cmd))?;
        masters = masters.saturating_add(1);
    }
    Ok(Copied { doc, masters, left_out })
}

/// A copy of the open stencil `stencil`: every master it holds that a person sees, those a listing does not show included, brought into the document of a new stencil as a
/// drop brings them. It is one copy: a style many masters use is brought once, and one meter bounds the whole of it.
///
/// # Errors
/// In words: the stencil holds more masters a person sees than a stencil may hold here ([`MAX_STENCIL_MASTERS`]), a master could not be read from the stencil, or could not be copied.
pub(crate) fn copy_of_opened(cmd: &str, stencil: &OpenedStencil, units: Units) -> Result<Copied> {
    let seen = stencil.entries().iter().filter(|entry| !entry.hidden).count();
    if seen > MAX_STENCIL_MASTERS {
        return Err(failed(cmd, format!("{} holds {seen} masters, and a stencil may hold 4,096 here: no copy was made", shown(stencil.name()))));
    }
    let mut doc = blank(cmd, units)?;
    let (mut masters, mut left_out) = (0_usize, 0_usize);
    let mut copying = Copying::of_masters();
    for entry in stencil.entries() {
        if entry.hidden {
            left_out = left_out.saturating_add(1);
            continue;
        }
        let (from, position) = stencil.source(entry).map_err(|why| failed(cmd, why))?;
        let brought = copying
            .bring(&mut doc, &from, position, stencil.identity(entry))
            .map_err(|why| failed(cmd, format!("{} cannot be copied: {why}", shown(&entry.name))))?;
        if brought.added {
            masters = masters.saturating_add(1);
        }
    }
    Ok(Copied { doc, masters, left_out })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/store/editable/tests.rs"]
mod tests;
