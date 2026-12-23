//! The door of the encoder that tests use and the program does not: one held value as an element.

use std::collections::HashMap;

use diacraft_container::xml::El;

use super::fragment;
use crate::model::{BlobSink, CodecError};

/// One held value of an ODF object, as an element that declares the namespace. What its record kept unknown is not in it: that is in the slot of the object
/// that owns the record, which a fragment of the value alone has not.
pub fn encode_held(held: &diacraft_doc::Held, blobs: &mut dyn BlobSink) -> Result<El, CodecError> {
    fragment(blobs, |enc| enc.held(held, &mut HashMap::new(), 0))
}
