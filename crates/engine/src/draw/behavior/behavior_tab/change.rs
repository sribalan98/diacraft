//! What a call changes: each box that is set (`None` leaves the cell).

use super::{Content, Field, Resize, Select};

/// What a call changes: each box that is set (`None` leaves the cell).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub show_handles: Option<bool>,
    pub show_control_handles: Option<bool>,
    pub show_box: Option<bool>,
    pub in_group: Option<Resize>,
    pub can_be_split: Option<bool>,
    pub splits: Option<bool>,
    pub non_printing: Option<bool>,
    pub joins_groups: Option<bool>,
    pub select: Option<Select>,
    pub own_content: Option<Content>,
    pub edit_group_text: Option<bool>,
    pub snap_to_members: Option<bool>,
    pub takes_drops: Option<bool>,
}

impl Change {
    /// The boxes that are set.
    pub fn fields(&self) -> impl Iterator<Item = Field> + '_ {
        let set = [
            self.show_handles.is_some(),
            self.show_control_handles.is_some(),
            self.show_box.is_some(),
            self.in_group.is_some(),
            self.can_be_split.is_some(),
            self.splits.is_some(),
            self.non_printing.is_some(),
            self.joins_groups.is_some(),
            self.select.is_some(),
            self.own_content.is_some(),
            self.edit_group_text.is_some(),
            self.snap_to_members.is_some(),
            self.takes_drops.is_some(),
        ];
        Field::ALL.into_iter().zip(set).filter(|(_, set)| *set).map(|(field, _)| field)
    }

    /// Whether no box is set.
    pub fn is_empty(&self) -> bool {
        *self == Change::default()
    }
}
