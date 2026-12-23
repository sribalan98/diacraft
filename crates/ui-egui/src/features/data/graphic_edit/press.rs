//! What a press in the dialog asks for, taken after the card is drawn.

/// What a press in the dialog asks for, taken after the card is drawn.
#[derive(Default)]
pub(super) struct Press {
    pub(super) ok: bool,
    pub(super) apply: bool,
    pub(super) cancel: bool,
    pub(super) new_item: bool,
    pub(super) edit_item: bool,
    pub(super) delete: bool,
    pub(super) up: bool,
    pub(super) down: bool,
}

impl Press {
    /// Whether anything was pressed.
    pub(super) fn any(&self) -> bool {
        [self.ok, self.apply, self.cancel, self.new_item, self.edit_item, self.delete, self.up, self.down].contains(&true)
    }
}
