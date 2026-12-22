//! What [`crate::reference_spans`] has the parser note as it reads: where each reference and each part of a path sits in the source.

use crate::{Qualifier, QuotedQualifier, RefSpan, Segment, SegmentSpan};

/// What [`crate::reference_spans`] has the parser note as it reads: where each reference and each part of a path sits in the source. A parse that notes nothing
/// (every parse but that one) holds none and pays for none of it.
#[derive(Default, Clone)]
pub(crate) struct Recorder {
    /// One slot for each name chain begun, in the order they began; the slot is filled when what was read is a reference (a call and a `TRUE` leave it empty).
    pub(super) refs: Vec<Option<RefSpan>>,
    /// The segments of the path being read.
    pub(super) segments: Vec<SegmentSpan>,
    /// The segments of the last path read: the path of the reference that has just been read, if it is one.
    pub(super) last_path: Vec<SegmentSpan>,
    /// The quoted names that begin a qualifier, listed for [`crate::quoted_qualifiers`] alone.
    pub(super) quoted: Option<Vec<QuotedQualifier>>,
}

impl Recorder {
    /// Lists the quoted name that begins `part`, a path that a `!` follows, with the qualifiers `before` it: when a list is asked for and no qualifier before it is a call.
    pub(super) fn note_quoted(&mut self, before: &[Qualifier], part: &[Segment]) {
        let (Some(list), Some(first)) = (self.quoted.as_mut(), self.last_path.first()) else { return };
        if before.iter().any(|q| matches!(q, Qualifier::Call { .. })) {
            return;
        }
        let mut chain = before.to_vec();
        chain.push(Qualifier::Path(part.to_vec()));
        list.push(QuotedQualifier { name: first.name.clone(), chain });
    }
}
