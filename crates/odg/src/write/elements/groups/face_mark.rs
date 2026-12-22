//! What a face's own style says it holds ([`FACE_ATTR`](super::FACE_ATTR)): the group's figure (`1`), or its words alone (`text`).

pub(crate) const FACE_VALUE: &str = "1";

pub(crate) const FACE_TEXT_VALUE: &str = "text";

/// What a face's own style says it holds ([`FACE_ATTR`](super::FACE_ATTR)): the group's figure (`1`), or its words alone (`text`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaceMark {
    /// `diacraft:face="1"`: the group's own figure, its words too when it has any.
    Figure,
    /// `diacraft:face="text"`: the group's words, on a custom shape with no fill and no line.
    Text,
}

impl FaceMark {
    /// The mark an attribute's value says, `None` for a value that is neither.
    pub(crate) fn of(value: &str) -> Option<FaceMark> {
        match value {
            FACE_VALUE => Some(FaceMark::Figure),
            FACE_TEXT_VALUE => Some(FaceMark::Text),
            _ => None,
        }
    }

    /// The attribute's value.
    pub(crate) fn value(self) -> &'static str {
        match self {
            FaceMark::Figure => FACE_VALUE,
            FaceMark::Text => FACE_TEXT_VALUE,
        }
    }
}
