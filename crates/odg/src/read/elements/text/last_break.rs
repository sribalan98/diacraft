//! The line break that ends a text and has no paragraph in the markup: DiaCraft's data on the shape says it ([`crate::ext::last_break`]).

use std::sync::Arc;

use diacraft_doc::{Shape, TextPart};

use crate::error::OdgError;
use crate::ext::last_break;
use crate::read::{Reader, cost};

/// Puts the line break at the end of the text that the markup gave the shape: a character of it, whose run of characters is copied and charged.
pub(crate) fn put_back(r: &mut Reader, shape: &mut Shape) -> Result<(), OdgError> {
    let copied = match shape.text.as_deref().and_then(|text| text.parts.last()) {
        Some(TextPart::Chars(chars)) => chars.len(),
        _ => 0,
    };
    r.take_model_bytes(copied.saturating_add(1))?;
    r.take_items(cost::TEXT_PART)?;
    last_break::add(Arc::make_mut(shape.text.get_or_insert_default()));
    Ok(())
}
