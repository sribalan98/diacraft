//! The master window: a master of the drawing, or of a stencil open for editing, opened as a document of its own and put back into its owner by
//! Update (to **-6**, **-11**). The commands are in `cmd::master_window`: this module is what they ask.
//!
//! **What the window holds** ([`open`]): one page named for the master, with the master's page sheet, shapes and connects and their `ID`s, and beside
//! it the owner's styles, themes, colours, faces and settings; no master, no other page and no comment. It is never written to a file.
//!
//! **What an Update does** ([`update`]): worked out first, from a read of the owner, and written in one step. The window's instances are made plain,
//! the master takes the window's page sheet, shapes and connects, its instances follow its shapes ([`refresh`]), connectors glued to a point the
//! master lost or moved are glued again ([`points`]), a member an instance loses is forgotten as a deleted shape is ([`taken`]), and the pages that
//! use the master are worked out again. An Update past [`UpdateCaps`], counted first, is refused in words and changes nothing.

mod open;
mod parts;
mod points;
mod refresh;
mod taken;
mod update;

pub(crate) use open::{WINDOW_PAGE, title_of, window_document};
pub(crate) use parts::listing;
pub(crate) use update::{Done, apply, plain_window, plan};

/// The most instances one Update reaches.
pub(crate) const MAX_UPDATED_INSTANCES: usize = 100_000;

/// The most members one Update adds to instances and takes away from them, all instances together.
pub(crate) const MAX_MEMBER_CHANGES: usize = 1_000_000;

/// How much one Update may change, counted before anything is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UpdateCaps {
    /// The most instances of the master the Update reaches.
    pub instances: usize,
    /// The most members the Update adds to instances and takes away from them.
    pub member_changes: usize,
}

impl Default for UpdateCaps {
    fn default() -> UpdateCaps {
        UpdateCaps { instances: MAX_UPDATED_INSTANCES, member_changes: MAX_MEMBER_CHANGES }
    }
}
