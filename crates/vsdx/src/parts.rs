//! The parts of a package beside its pages: comments, validation, properties, data parts, shape data sets and what a drawing elsewhere has no place for.

pub mod comments;
pub mod validation;

pub(crate) mod data_parts;
pub(crate) mod macro_type;
pub(crate) mod props;
pub(crate) mod shape_data_sets;

mod candidates;
