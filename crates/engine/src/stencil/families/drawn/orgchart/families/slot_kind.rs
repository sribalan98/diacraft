//! The form of a portrait slot.

/// The form of a portrait slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SlotKind {
    Disk,
    Square,
    Diamond,
}

impl SlotKind {
    pub(crate) fn word(self) -> &'static str {
        match self {
            SlotKind::Disk => "disk",
            SlotKind::Square => "square",
            SlotKind::Diamond => "diamond",
        }
    }
}
