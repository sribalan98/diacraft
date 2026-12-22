//! How a formula calls a function: the function's entry in the registry, the conversions its arguments declare, the calls that write (`SETF`).

pub(crate) mod convert;
pub(crate) mod registry;
pub(crate) mod setf;
pub(super) mod site;
