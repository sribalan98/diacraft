//! What the program remembers of its floating windows, for the running program: which float and where, where each last stood, which were closed while floating, and the size each had docked.

use egui::{Pos2, Vec2};

use super::Window;
use crate::window::inner_window::Place;

/// What the program remembers of its floating windows, for the running program: which float and where, where each last stood, which were closed while floating, and
/// the size each had docked. Never more than one entry for each [`Window`].
#[derive(Debug, Default)]
pub struct Floats {
    /// The windows over the drawing.
    list: Vec<(Window, Place)>,
    /// Where each window last floated: a window floated again, or opened again after it was closed while floating, stands there.
    kept: Vec<(Window, Place)>,
    /// The windows closed while they floated: opened again, they float.
    reopen: Vec<Window>,
    /// The size each window had in its dock in the last frame: a window that floats from its dock has it.
    docked: Vec<(Window, Vec2)>,
    /// A drag of a title: the window, and where the pointer took hold of it, from the window's corner.
    pub(crate) grab: Option<(Window, Vec2)>,
}

impl Floats {
    /// Where `window` floats; `None` while it does not.
    pub fn place(&self, window: Window) -> Option<Place> {
        self.list.iter().find(|(w, _)| *w == window).map(|(_, place)| *place)
    }

    /// Whether `window` floats.
    pub(crate) fn is_floating(&self, window: Window) -> bool {
        self.place(window).is_some()
    }

    /// The windows that float, with their places.
    pub fn iter(&self) -> impl Iterator<Item = (Window, Place)> + '_ {
        self.list.iter().copied()
    }

    /// How many windows float.
    pub fn count(&self) -> usize {
        self.list.len()
    }

    /// Floats `window` at `place`, which is then where it stands the next time it floats.
    pub fn set(&mut self, window: Window, place: Place) {
        put(&mut self.list, window, place);
        put(&mut self.kept, window, place);
        self.reopen.retain(|w| *w != window);
    }

    /// Moves the corner of a window that floats; nothing for one that does not.
    pub fn move_to(&mut self, window: Window, pos: Pos2) {
        if let Some(place) = self.place(window) {
            self.set(window, Place { pos, ..place });
        }
    }

    /// Docks `window`: it floats no more, and does not float again by itself. → whether it floated.
    pub fn dock(&mut self, window: Window) -> bool {
        let before = self.list.len();
        self.list.retain(|(w, _)| *w != window);
        self.reopen.retain(|w| *w != window);
        self.list.len() != before
    }

    /// Closes `window` the way a close button does: one that floated comes back floating when it opens again. → whether it floated.
    pub fn close(&mut self, window: Window) -> bool {
        let floated = self.dock(window);
        if floated {
            self.reopen.push(window);
        }
        floated
    }

    /// The place of a window that was closed while it floated and is opened now: it is taken from the list of those that float again.
    pub(crate) fn take_reopen(&mut self, window: Window) -> Option<Place> {
        let at = self.reopen.iter().position(|w| *w == window)?;
        self.reopen.remove(at);
        self.kept(window)
    }

    /// Where `window` last floated.
    pub fn kept(&self, window: Window) -> Option<Place> {
        self.kept.iter().find(|(w, _)| *w == window).map(|(_, place)| *place)
    }

    /// Notes the size `window` has in its dock.
    pub(crate) fn note_docked(&mut self, window: Window, size: Vec2) {
        put(&mut self.docked, window, size);
    }

    /// The size `window` had in its dock in the last frame.
    pub(crate) fn docked_size(&self, window: Window) -> Option<Vec2> {
        self.docked.iter().find(|(w, _)| *w == window).map(|(_, size)| *size)
    }

    /// Whether a floating window stands over `at`: what is let go there goes to the window and not to the drawing under it.
    pub fn covers(&self, at: Pos2) -> bool {
        self.list.iter().any(|(_, place)| place.rect().contains(at))
    }
}

/// `entry` put in `list` in place of the one for the same window, or at the end.
fn put<T>(list: &mut Vec<(Window, T)>, window: Window, entry: T) {
    match list.iter_mut().find(|(w, _)| *w == window) {
        Some(slot) => slot.1 = entry,
        None => list.push((window, entry)),
    }
}
