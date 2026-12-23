//! A shape's data: Shape Data rows and sets, fields, names, links and the data linked from a data set.

pub mod fields;
pub mod links;
pub mod shapedata;
pub mod shapedata_sets;

pub(crate) mod component_tags;
pub(crate) mod data_linking;
pub(crate) mod data_refresh;
pub(super) mod entry_names;
pub(super) mod link_page_ref;
pub(crate) mod names;
pub(super) mod rename;
pub(super) mod row_names;
