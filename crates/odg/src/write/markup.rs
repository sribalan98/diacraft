//! The markup a save reads and makes: where the elements of a part lie in its bytes, the text of a new element, the kept markup a part may take,
//! lengths as they are written.

pub(super) mod emit;
pub(crate) mod kept;
pub(crate) mod lengths;
pub(super) mod links;
pub(super) mod scan;

pub(crate) use scan::Kind;
