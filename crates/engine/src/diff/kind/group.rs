//! The group of the Compare pane's filters a kind is shown under.

/// The groups, in the order the pane lists them.
pub const GROUPS: [Group; 8] =
    [Group::Added, Group::Removed, Group::MovedOrResized, Group::Text, Group::Format, Group::Data, Group::Connections, Group::Other];

/// The group of the Compare pane's filters a kind is shown under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    Added,
    Removed,
    MovedOrResized,
    Text,
    Format,
    Data,
    Connections,
    Other,
}

impl Group {
    /// The stable id of the group.
    pub fn id(self) -> &'static str {
        match self {
            Group::Added => "added",
            Group::Removed => "removed",
            Group::MovedOrResized => "moved_or_resized",
            Group::Text => "text",
            Group::Format => "format",
            Group::Data => "data",
            Group::Connections => "connections",
            Group::Other => "other",
        }
    }

    /// The words of the pane's filter.
    pub fn words(self) -> &'static str {
        match self {
            Group::Added => "Added",
            Group::Removed => "Removed",
            Group::MovedOrResized => "Moved or resized",
            Group::Text => "Text",
            Group::Format => "Format",
            Group::Data => "Data",
            Group::Connections => "Connections",
            Group::Other => "Other",
        }
    }
}
