//! Masters copied into a stencil of My Shapes: always added, never matched with one the stencil holds.
//!
//! A name the stencil holds already gains `.1`, `.2` and so on. The styles, colours and faces a master uses come with it (`bring_master`).

use std::sync::Arc;

use diacraft_doc::{Document, Master};

use crate::cmd::masters;
pub(crate) use crate::stencil::master_add::MAX_STENCIL_MASTERS;
use crate::stencil::{Copying, Identity};

/// A master to copy: the document it is in, and where.
pub(crate) struct Picked {
    pub doc: Document,
    pub position: usize,
}

/// A master that was added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Added {
    /// Its `ID` in the target.
    pub id: u32,
    /// The name it was given.
    pub name: String,
    /// The name the master had where it was copied from.
    pub from: String,
    /// What the copy brought with it (styles, colours and faces), and what a person should know of it, in words.
    pub brought: usize,
    pub notes: Vec<String>,
}

/// The name a master is called by: its `Name`, else its `NameU`, else `Master`. Each is taken only where it is not blank, as a listing names a master.
pub(crate) fn name_of_master(master: &Master) -> String {
    masters::first_name(master).map_or_else(|| "Master".to_owned(), str::to_owned)
}

/// Adds a copy of the master `picked` is to `target`, as one of the masters `copying` copies, as a master of its own, named as the master was or `.1`, `.2` and so on after that where the target holds the name.
/// `stencil` is the name the stencil is called by, for the words of a refusal.
///
/// # Errors
/// In words, and the target is as it was: the stencil holds [`MAX_STENCIL_MASTERS`] masters, the master cannot be copied (a picture, an object or another part of its file, more than a copy reads),
/// or the master has no such place.
pub(crate) fn add_copy(copying: &mut Copying, target: &mut Document, picked: &Picked, stencil: &str) -> Result<Added, String> {
    add_copy_within(copying, target, picked, stencil, MAX_STENCIL_MASTERS)
}

/// [`add_copy`] for a stencil that may hold `most` masters, which a test sets small.
pub(crate) fn add_copy_within(copying: &mut Copying, target: &mut Document, picked: &Picked, stencil: &str, most: usize) -> Result<Added, String> {
    if target.masters.len() >= most {
        return Err(format!("{stencil} holds {most} masters, the most a stencil may hold here."));
    }
    let master = picked.doc.masters.get(picked.position).ok_or("the stencil has no such master")?;
    let from = name_of_master(master);
    let name = masters::apart(target, &from);
    // The copy is made from a copy of the source named as it will be, and brought with no identity to match by, so that no master of the target is taken for it.
    let mut source = picked.doc.clone();
    if let Some(slot) = source.masters.get_mut(picked.position) {
        let renamed = Arc::make_mut(slot);
        renamed.name = Some(Arc::from(name.as_str()));
        if renamed.name_u.is_some() {
            renamed.name_u.clone_from(&renamed.name);
        }
    }
    let identity = Identity { unique_is_unique: false, base_is_unique: false };
    let brought = copying.bring(target, &source, picked.position, identity).map_err(|why| format!("{from} cannot be copied: {why}"))?;
    if !brought.added {
        return Err(format!("{from} cannot be copied: {stencil} holds it already."));
    }
    Ok(Added { id: brought.id, name, from, brought: brought.styles_added + brought.colours_added + brought.faces_added, notes: brought.notes })
}
