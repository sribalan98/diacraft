use super::{MAIN_LOOKS, TOPIC_LOOKS};

/// The bytes the topics' looks take in the program.
pub(in crate::stencil::hooks) const TABLE_BYTES: usize = size_of_val(&MAIN_LOOKS) + size_of_val(&TOPIC_LOOKS);
