//! What one frame's input says to a resize: where the pointer is, the keys held and the buttons.

use egui::{Context, Key, Modifiers, PointerButton, Pos2};

use crate::edit::held_keys;

/// What one frame's input says to a resize: where the pointer is, the keys held and the buttons.
pub(super) struct Frame {
    pub(super) pointer: Option<Pos2>,
    pub(super) mods: Modifiers,
    pub(super) pressed: bool,
    pub(super) released: bool,
    pub(super) down: bool,
    pub(super) escape: bool,
    pub(super) lost_focus: bool,
}

impl Frame {
    pub(super) fn read(ctx: &Context) -> Self {
        ctx.input(|i| Self {
            pointer: i.pointer.latest_pos().filter(|p| p.x.is_finite() && p.y.is_finite()),
            mods: held_keys(i),
            pressed: i.pointer.button_pressed(PointerButton::Primary),
            released: i.pointer.primary_released(),
            down: i.pointer.primary_down(),
            escape: i.key_pressed(Key::Escape),
            lost_focus: i.events.iter().any(|event| matches!(event, egui::Event::WindowFocused(false))),
        })
    }
}
