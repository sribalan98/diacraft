//! The namespaces of a file, and which an element is in. A prefix means what the declarations in force at it say, whatever it is called.

mod at;
mod names;
mod space;

pub(crate) use at::At;
pub(crate) use names::Names;
pub(crate) use space::Space;
