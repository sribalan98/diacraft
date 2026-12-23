//! The doors of the decoder that tests use and the program does not: the check of a decode that keeps nothing, and the read of one held value.

use diacraft_container::xml::El;

use super::{Dec, Slices, decode_parts, finish, fragment_scope};
use crate::model::ext::Ordinals;
use crate::model::vocab::el;
use crate::model::{BlobSource, Budget, CodecError, DecodeNote, PartSource};

/// A decode that keeps nothing of the pages and masters it reads: each is read, charged to `budget`, and let go before the next, so that what it holds at the
/// most is the document and one part. What it says is what [`decode`](crate::model::decode::decode) would say of the same parts and the same budget, and so what the check of a save says.
pub fn check_decodes(
    document: &El,
    pages: &[&El],
    masters: &[&El],
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<(), CodecError> {
    check_decodes_from(document, &mut Slices { pages, masters }, blobs, budget, notes)
}

/// [`check_decodes`], with the parts asked for one at a time from `parts`.
pub fn check_decodes_from<S: PartSource>(
    document: &El,
    parts: &mut S,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<(), CodecError> {
    decode_parts(document, parts, blobs, budget, notes, false).map(drop)
}

/// A held value, from the element [`encode_held`](crate::model::encode::seams::encode_held) made, within `budget`. What the value's record kept unknown has no owner here to be
/// kept in, so it is counted as unknown.
pub fn decode_held(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<diacraft_doc::Held, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.begin_part("held");
    let sc = fragment_scope(&mut dec, el)?;
    let word = if sc.is(el, el::LINK) { el::LINK } else { el::HELD };
    let out = dec.held((el, word), &sc, &mut Ordinals::default())?;
    let lost = u64::try_from(dec.keyed.entries.len()).unwrap_or(u64::MAX);
    dec.unknown = dec.unknown.saturating_add(lost);
    finish(dec)?;
    Ok(out)
}
