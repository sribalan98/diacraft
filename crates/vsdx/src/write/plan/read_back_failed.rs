//! What a save says when the file it made cannot be read back.

use diacraft_opc::{OpcError, XmlError};

use crate::error::LimitKind;
use crate::write::WriteError;
use crate::{ErrorKind, VsdxError};

/// What a save says of a drawing whose file is past what the reader takes.
const PAST_THE_READER: &str = "the file just made is larger than a file of this type that DiaCraft opens, or one of its pages is, so it was not kept";

/// What a save says when the memory left does not hold the check of the file it made.
const NO_ROOM_TO_CHECK: &str =
    "there is not enough memory left to check the file just made (it is as large as the parts and pictures it holds), so it was not kept";

impl WriteError {
    /// Whether the file was made and the memory left does not hold the check of it: a caller that lets go of something else it holds may save after all.
    #[must_use]
    pub fn is_for_the_check(&self) -> bool {
        matches!(self, WriteError::Limit(words) if *words == NO_ROOM_TO_CHECK)
    }
}

/// The error a check of the file just made gives: **a read that ran out of memory says so, in the words of a save** (the file was made, and what is left of the memory does not hold the check of it: the file
/// is not kept), and not that the file does not read, which it was never found not to. Any other failure is a file that does not read back.
pub(crate) fn read_back_failed(e: VsdxError) -> WriteError {
    match e {
        // The reader's budget, and the memory of the process running out while a part of the file is inflated (the container's `try_reserve`): both are a check the memory left does not hold.
        VsdxError::Limit { kind: LimitKind::Memory, .. } | VsdxError::Package(OpcError::OutOfMemory { .. }) => WriteError::Limit(NO_ROOM_TO_CHECK),
        // Groups nested deeper than the reader follows are no size: another file of this type, or less in this one, holds them no better.
        VsdxError::Xml { error: XmlError::TooDeep { .. }, .. } | VsdxError::Package(OpcError::Xml { error: XmlError::TooDeep { .. }, .. }) => {
            WriteError::SelfCheck(e.to_string())
        }
        // Nor is a file past what the reader takes one that does not read: the drawing is larger than a file of this type.
        other if other.kind() == ErrorKind::TooBig => WriteError::Limit(PAST_THE_READER),
        other => WriteError::SelfCheck(other.to_string()),
    }
}
