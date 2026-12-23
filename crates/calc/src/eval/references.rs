//! What a reference in a formula names: a sheet, a shape, a page, a master, a style, a row or a cell, found by a qualifier, a name or a number.

pub mod row_refs;

pub(crate) mod locate;
pub(crate) mod names;
pub(crate) mod parts;
pub(crate) mod refs;
pub(crate) mod row_names;
pub(crate) mod shapes;
