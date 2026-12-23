//! A frame in which the box is asked to copy or cut, as the box was before egui handled it.

use egui::text::CCursorRange;
use egui::{Context, Event, OutputCommand};

use super::Taken;

/// A frame in which the box is asked to copy or cut, as the box was before egui handled it.
pub(in crate::edit) struct Watch {
    /// The box's characters.
    before: String,
    /// How many commands egui's output held.
    commands: usize,
}

impl Watch {
    /// A watch of this frame, when it asks the box, which holds `text`, to copy or cut. Made before the box is drawn.
    pub(in crate::edit) fn of(ctx: &Context, text: &str) -> Option<Watch> {
        let asked = ctx.input(|i| i.events.iter().any(|event| matches!(event, Event::Copy | Event::Cut)));
        asked.then(|| Watch { before: text.to_owned(), commands: ctx.output(|o| o.commands.len()) })
    }

    /// What egui took, from the copy it put on its output, the caret it left and the characters the box holds now (`after`). Read as soon as the box is drawn.
    /// `None` when it took nothing, and when the three do not agree, as after another change to the box in the same frame: egui's own copy stands then.
    pub(in crate::edit) fn taken(self, ctx: &Context, after: &str, cursor: Option<CCursorRange>) -> Option<Taken> {
        let cursor = cursor?;
        let (copied, end) = ctx.output(|o| {
            let copied = o.commands.get(self.commands..)?.iter().rev().find_map(|command| match command {
                OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            })?;
            Some((copied, o.commands.len()))
        })?;
        // A copy leaves the selection as it was; a cut leaves the caret where what it took began.
        let (from, to) = if after == self.before {
            let [from, to] = cursor.sorted_cursors();
            (from.index.0, to.index.0)
        } else {
            let at = cursor.primary.index.0;
            (at, at.checked_add(copied.chars().count())?)
        };
        agrees(&self.before, after, &copied, from, to).then_some(Taken { text: self.before, from, to, commands: self.commands..end })
    }
}

/// Whether `copied` is the characters `from..to` of `before`, and `after` is `before` as it was (a copy) or without them (a cut).
fn agrees(before: &str, after: &str, copied: &str, from: usize, to: usize) -> bool {
    let range = before.chars().skip(from).take(to.saturating_sub(from));
    range.eq(copied.chars()) && (before == after || before.chars().take(from).chain(before.chars().skip(to)).eq(after.chars()))
}
