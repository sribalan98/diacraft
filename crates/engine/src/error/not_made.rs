//! Why a save made no file.

use std::fmt;

use super::EngineError;

/// The class words by which a writer refuses a drawing for its size: a cap of the format, of the reader that checks the file, or of the memory of a save.
const SIZES: [&str; 12] = [
    "write_limit",
    "model_limit",
    "model_too_complex",
    "too_large",
    "package_too_large",
    "part_too_large",
    "too_many_parts",
    "zip_ratio_exceeded",
    "inflate_too_large",
    "xml_too_complex",
    "too_much_xml",
    "out_of_memory",
];

/// Why a save made no file. [`EngineError`] is what the command answers; the kind tells the save what else it can do.
#[derive(Debug)]
pub(crate) enum NotMade {
    /// The save would hold more than a save may: `beside` is what it holds beside what the session holds. Letting go of what the session keeps beside the drawing may make the room.
    NoRoom { beside: u64, refusal: EngineError },
    /// The drawing is larger than a file of the type holds, or than the save of one has the memory for: a file of another type may take it.
    TooLarge(EngineError),
    /// Any other reason.
    Refused(EngineError),
}

impl NotMade {
    /// The reason `refusal`, which is one of a size when `too_large`.
    pub(crate) fn of(refusal: EngineError, too_large: bool) -> NotMade {
        if too_large { NotMade::TooLarge(refusal) } else { NotMade::Refused(refusal) }
    }

    /// The reason `refusal` of a writer that refused with the class word `class`.
    pub(crate) fn of_class(refusal: EngineError, class: &str) -> NotMade {
        NotMade::of(refusal, SIZES.contains(&class))
    }
}

impl fmt::Display for NotMade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NotMade::NoRoom { refusal, .. } | NotMade::TooLarge(refusal) | NotMade::Refused(refusal) => refusal.fmt(f),
        }
    }
}

impl From<EngineError> for NotMade {
    fn from(refusal: EngineError) -> NotMade {
        NotMade::Refused(refusal)
    }
}

impl From<NotMade> for EngineError {
    fn from(not: NotMade) -> EngineError {
        match not {
            NotMade::NoRoom { refusal, .. } | NotMade::TooLarge(refusal) | NotMade::Refused(refusal) => refusal,
        }
    }
}
