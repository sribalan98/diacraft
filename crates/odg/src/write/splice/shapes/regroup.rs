//! A shape of the file moved into or out of a group: the elements of a page whose tree the model
//! changed are put into the lists (the page, a `draw:g` of the file, a new `draw:g`) that hold their shapes in the model.
//!
//! An element moves whole, from its start tag to its end tag, with every edit the save makes inside it. Of the elements that stay in their list, a
//! longest run that keeps its order stays, and every other element goes after the stayer before it in the model's order, or before the first that
//! stays. A shape in a hyperlink (`draw:a`) moves in it. Elements that are no shapes and a group's face stay where they are, and those of a group
//! taken apart move out with its members, but for the hyperlinks round the group, which go with it. A move drops
//! `draw:z-index` from an element inside a `draw:g`, renumbers a page's top level when its shapes carry it, and declares on the element a namespace
//! of the group it leaves. Other pages are written by [`plan`](super::super::super::changes::plan).
mod lists;
mod tree;

use super::super::super::WriteError;
pub(in crate::write) use lists::{gone, place};
pub(crate) use tree::Tree;

/// A list of the page that holds shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ListAt {
    Page,
    /// The `draw:g` of the file with this ordinal.
    File(u32),
    /// The new group at this place among the new shapes.
    New(usize),
}

/// A shape in a list: an element of the file, by its ordinal, or a new shape, by its place among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    File(u32),
    New(usize),
}

fn starved(held: usize) -> WriteError {
    WriteError::Limit { what: "memory for the plan of a page", max: held as u64 }
}
