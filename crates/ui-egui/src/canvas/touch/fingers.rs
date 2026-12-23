//! The fingers on the screen, and the gestures they make: which finger taps, holds, drags or pinches.
//!
//! It takes touches and says what was done ([`Gesture`]); what a gesture means on the drawing or in the Shapes window is the window's business. A finger
//! put down may move up to [`super::SLOP`] points and still be a tap or a hold. One finger may rest while another taps. Two
//! fingers pinch. A third finger is ignored, and after one of two pinching fingers is lifted the other does nothing until it is
//! lifted too.

mod finger;

use finger::Finger;

use std::time::Duration;

use egui::{Pos2, pos2};

/// The least distance between two fingers, in points, at which the ratio of a pinch is read: fingers on top of one another give no ratio.
const LEAST_SPREAD: f32 = 1.0;

/// What lies under a finger that is put down, which says what a second finger means while it rests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Under {
    /// Nothing a second finger adds to: a second finger pinches.
    #[default]
    Nothing,
    /// A shape of the drawing: a second finger that only taps adds to the selection.
    Shape,
    /// A master of the Shapes window: a second finger that only taps drops it there.
    Master,
}

/// What a finger or two did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Gesture {
    /// The one finger has gone past the slop: a drag that began where it came down, and is at `at` now.
    DragStart {
        start: Pos2,
        at: Pos2,
    },
    DragMove {
        at: Pos2,
    },
    DragEnd {
        at: Pos2,
    },
    /// The drag under way is called off, as Escape calls it off (a second finger, a lost touch).
    DragOff,
    /// Down and up within [`TAP_TIME`](super::TAP_TIME) without moving more than [`SLOP`](super::SLOP) points. `at` is where the finger came down.
    Tap {
        at: Pos2,
    },
    /// Down longer than that and lifted without having moved.
    Hold {
        at: Pos2,
    },
    /// A second finger tapped at `at` while the first rested where it came down (`held`).
    HeldTap {
        held: Pos2,
        at: Pos2,
    },
    /// Two fingers moved: the point between them went from `from` to `to`, and their spread grew by `factor`.
    Pinch {
        from: Pos2,
        to: Pos2,
        factor: f32,
    },
}

#[derive(Clone, Copy, Debug, Default)]
enum State {
    #[default]
    Idle,
    One {
        finger: Finger,
        under: Under,
        dragging: bool,
        /// Another finger tapped while this one rested: lifting this one does nothing.
        used: bool,
    },
    /// The first finger rests and a second is down.
    Resting {
        finger: Finger,
        second: Finger,
        under: Under,
        used: bool,
    },
    Two {
        a: Finger,
        b: Finger,
    },
    /// The gesture is over: the fingers still down are waited for.
    Spent {
        left: [Option<u64>; 2],
    },
}

/// The fingers on the screen.
#[derive(Debug, Default)]
pub(crate) struct Fingers {
    state: State,
}

impl Fingers {
    /// Whether any finger is down.
    pub(crate) fn any(&self) -> bool {
        !matches!(self.state, State::Idle)
    }

    /// Whether the one finger down is at rest: not moved past the slop, not dragging.
    pub(crate) fn resting(&self) -> Option<Pos2> {
        match self.state {
            State::One { finger, dragging: false, .. } | State::Resting { finger, .. } => Some(finger.start),
            _ => None,
        }
    }

    /// The finger the gesture is made of has been used by a second finger's tap: lifting it adds nothing.
    pub(crate) fn use_resting(&mut self) {
        match &mut self.state {
            State::One { used, .. } | State::Resting { used, .. } => *used = true,
            _ => {}
        }
    }

    /// A finger is put down. A finger of the same `id` still held down was lost: the old gesture is called off first.
    pub(crate) fn start(&mut self, id: u64, at: Pos2, now: Duration, under: Under, out: &mut Vec<Gesture>) {
        if self.holds(id) {
            self.cancel(out);
        }
        let new = Finger::new(id, at, now);
        self.state = match self.state {
            State::Idle => State::One { finger: new, under, dragging: false, used: false },
            State::One { finger, under, dragging: false, used } if under != Under::Nothing && !finger.moved => {
                State::Resting { finger, second: new, under, used }
            }
            State::One { finger, dragging, .. } => {
                if dragging {
                    out.push(Gesture::DragOff);
                }
                State::Two { a: finger, b: new }
            }
            other => other,
        };
    }

    /// A finger moved.
    pub(crate) fn moved(&mut self, id: u64, at: Pos2, out: &mut Vec<Gesture>) {
        match self.state {
            State::One { mut finger, under, dragging, used } if finger.id == id => {
                finger.go(at);
                let now_dragging = dragging || finger.moved;
                if now_dragging && !dragging {
                    out.push(Gesture::DragStart { start: finger.start, at });
                } else if now_dragging {
                    out.push(Gesture::DragMove { at });
                }
                self.state = State::One { finger, under, dragging: now_dragging, used };
            }
            State::Resting { finger, second, under, used } => self.moved_resting((finger, second, under, used), id, at, out),
            State::Two { mut a, mut b } if a.id == id || b.id == id => {
                let (from, spread) = between(a.at, b.at);
                if a.id == id {
                    a.go(at)
                } else {
                    b.go(at)
                }
                let (to, spread_now) = between(a.at, b.at);
                let factor = if spread >= LEAST_SPREAD && spread_now >= LEAST_SPREAD { spread_now / spread } else { 1.0 };
                out.push(Gesture::Pinch { from, to, factor });
                self.state = State::Two { a, b };
            }
            _ => {}
        }
    }

    /// A finger moved while the first rested: a pinch if the first was on a shape and either has left its place, else the second is let be.
    fn moved_resting(&mut self, state: (Finger, Finger, Under, bool), id: u64, at: Pos2, out: &mut Vec<Gesture>) {
        let (mut finger, mut second, under, used) = state;
        let first = finger.id == id;
        if first {
            finger.go(at);
        } else if second.id == id {
            second.go(at);
        } else {
            return;
        }
        let pinch = under == Under::Shape && !used && (finger.moved || second.moved);
        if pinch {
            let (from, spread) = between(finger.start, second.start);
            let (to, spread_now) = between(finger.at, second.at);
            let factor = if spread >= LEAST_SPREAD && spread_now >= LEAST_SPREAD { spread_now / spread } else { 1.0 };
            out.push(Gesture::Pinch { from, to, factor });
            self.state = State::Two { a: finger, b: second };
        } else if first && finger.moved {
            // The resting finger drags after all: the second is let be.
            out.push(Gesture::DragStart { start: finger.start, at });
            self.state = State::One { finger, under, dragging: true, used };
        } else {
            self.state = State::Resting { finger, second, under, used };
        }
    }

    /// A finger is lifted.
    pub(crate) fn ended(&mut self, id: u64, at: Pos2, now: Duration, out: &mut Vec<Gesture>) {
        match self.state {
            State::One { finger, .. } if finger.id == id => {
                // A lift where the finger already was is no move.
                if at != finger.at {
                    self.moved(id, at, out);
                }
                if let State::One { finger, dragging, used, .. } = self.state {
                    if dragging {
                        out.push(Gesture::DragEnd { at: finger.at });
                    } else if !used {
                        out.push(if finger.taps(now) { Gesture::Tap { at: finger.start } } else { Gesture::Hold { at: finger.start } });
                    }
                }
                self.state = State::Idle;
            }
            State::Resting { finger, mut second, under, used } if second.id == id => {
                second.go(at);
                if second.taps(now) {
                    out.push(Gesture::HeldTap { held: finger.start, at: second.start });
                }
                self.state = State::One { finger, under, dragging: false, used };
            }
            State::Resting { finger, second, .. } if finger.id == id => self.state = State::Spent { left: [Some(second.id), None] },
            State::Two { a, b } if a.id == id || b.id == id => {
                let other = if a.id == id { b.id } else { a.id };
                self.state = State::Spent { left: [Some(other), None] };
            }
            State::Spent { mut left } => {
                for slot in &mut left {
                    if *slot == Some(id) {
                        *slot = None;
                    }
                }
                self.state = if left.iter().all(Option::is_none) { State::Idle } else { State::Spent { left } };
            }
            _ => {}
        }
    }

    /// A touch was lost: a drag under way is called off. The fingers still down are waited for.
    pub(crate) fn lost(&mut self, id: u64, out: &mut Vec<Gesture>) {
        if !self.holds(id) {
            return;
        }
        if matches!(self.state, State::One { dragging: true, .. }) {
            out.push(Gesture::DragOff);
        }
        let left = match self.state {
            State::Resting { finger, second, .. } => [Some(finger.id), Some(second.id)],
            State::Two { a, b } => [Some(a.id), Some(b.id)],
            State::Spent { left } => left,
            _ => [None, None],
        };
        let left = left.map(|slot| slot.filter(|other| *other != id));
        self.state = if left.iter().all(Option::is_none) { State::Idle } else { State::Spent { left } };
    }

    /// The gesture is called off while its fingers stay down (the window lost the keyboard): they are waited for, and do nothing more.
    pub(crate) fn abandon(&mut self, out: &mut Vec<Gesture>) {
        if matches!(self.state, State::One { dragging: true, .. }) {
            out.push(Gesture::DragOff);
        }
        let left = match self.state {
            State::Idle => return,
            State::One { finger, .. } => [Some(finger.id), None],
            State::Resting { finger, second, .. } => [Some(finger.id), Some(second.id)],
            State::Two { a, b } => [Some(a.id), Some(b.id)],
            State::Spent { left } => left,
        };
        self.state = State::Spent { left };
    }

    /// Everything is forgotten: a finger of the same id came down again.
    pub(crate) fn cancel(&mut self, out: &mut Vec<Gesture>) {
        if matches!(self.state, State::One { dragging: true, .. }) {
            out.push(Gesture::DragOff);
        }
        self.state = State::Idle;
    }

    /// Whether `id` is a finger of the gesture.
    fn holds(&self, id: u64) -> bool {
        match self.state {
            State::Idle => false,
            State::One { finger, .. } => finger.id == id,
            State::Resting { finger, second, .. } => finger.id == id || second.id == id,
            State::Two { a, b } => a.id == id || b.id == id,
            State::Spent { left } => left.contains(&Some(id)),
        }
    }
}

/// The point between two places and their distance.
fn between(a: Pos2, b: Pos2) -> (Pos2, f32) {
    (pos2((a.x + b.x) / 2.0, (a.y + b.y) / 2.0), (a - b).length())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/touch/fingers/tests.rs"]
mod tests;
